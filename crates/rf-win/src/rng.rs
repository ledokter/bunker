//! Oxyplore's own random generator, built the way Bitcoin Core builds its own (`src/random.cpp`): no single source is trusted.
//!
//! WHY NOT THE SYSTEM'S GENERATOR ALONE: if one source is weak, broken or watched (a flawed processor instruction, a compromised
//! system library), the others still make the output unpredictable. The system's generator stays one of the sources, beside the
//! processor's hardware generator (RDSEED, else RDRAND), fine clocks and the process's own state (ASLR addresses, free memory).
//!
//! HOW, as in Bitcoin Core:
//! - a pool of 32 bytes, in memory only, is fed by every source, each one labelled with its name and length so no source can pass
//!   for another, and mixed by SHA-512 with the pool's previous state: 32 bytes of the hash become the new pool, the other 32 are
//!   the key of one output. SHA-512 is one-way: reading the pool today does not give back the keys it handed out before;
//! - the output is ChaCha20's keystream under that key. ChaCha20 needs no hardware help (no AES instructions) and was made to be
//!   fast on small processors; its first 32 bytes become the next key and are never handed out (Bitcoin's `FastRandomContext`
//!   rekey), so a key stolen mid-output does not give back what came before;
//! - every call adds the clocks to the pool (cheap); every source is read again at the first call, then each minute or each
//!   64 MiB handed out, whichever comes first;
//! - the first seeding checks itself: two outputs that are equal or all zeros mean a broken generator, and the program stops
//!   rather than hand out predictable bytes in silence.
//!
//! SHA-512 and ChaCha20 come from the `sha2` and `chacha20` crates: no primitive is written here, only the assembly.

use std::sync::Mutex;
use std::sync::atomic::{Ordering, compiler_fence};
use std::time::{Duration, Instant};

use chacha20::cipher::{KeyIvInit, StreamCipher};
use chacha20::{ChaCha20, Key, Nonce};
use sha2::{Digest, Sha512};

/// The pool is fed by every source again after this long…
const RESEED_EVERY: Duration = Duration::from_secs(60);
/// …or after this many bytes handed out, whichever comes first.
const RESEED_BYTES: u64 = 64 * 1024 * 1024;

struct Pool {
    state: [u8; 32],
    counter: u64,
    seeded_at: Option<Instant>,
    since_seed: u64,
}

static POOL: Mutex<Pool> = Mutex::new(Pool { state: [0; 32], counter: 0, seeded_at: None, since_seed: 0 });

/// Overwrites `b` with zeros in a way the compiler may not drop as useless (the bytes are read no more): a key or the pool's
/// state does not linger in memory after use.
fn wipe(b: &mut [u8]) {
    for x in b.iter_mut() {
        unsafe { std::ptr::write_volatile(x, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

/// Adds one source to the hash: its name and length first, so no source can pass for another.
fn feed(h: &mut Sha512, name: &str, data: &[u8]) {
    h.update((name.len() as u64).to_le_bytes());
    h.update(name.as_bytes());
    h.update((data.len() as u64).to_le_bytes());
    h.update(data);
}

/// The clocks: fine, cheap, and different at every call (the performance counter, the processor's cycle counter, the wall
/// clock, the tick count).
fn feed_clocks(h: &mut Sha512) {
    let mut qpc = 0i64;
    let _ = unsafe { windows::Win32::System::Performance::QueryPerformanceCounter(&mut qpc) };
    feed(h, "qpc", &qpc.to_le_bytes());
    #[cfg(target_arch = "x86_64")]
    feed(h, "tsc", &unsafe { std::arch::x86_64::_rdtsc() }.to_le_bytes());
    let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    feed(h, "wall", &wall.to_le_bytes());
    feed(h, "tick", &unsafe { windows::Win32::System::SystemInformation::GetTickCount64() }.to_le_bytes());
}

/// The processor's hardware generator: RDSEED (true entropy) when it has it, else RDRAND; four 64-bit words, each retried a few
/// times (the instruction may say "not ready"). Nothing on a processor without either.
#[cfg(target_arch = "x86_64")]
fn hardware(h: &mut Sha512) {
    #[target_feature(enable = "rdseed")]
    unsafe fn seed(v: &mut u64) -> bool {
        std::arch::x86_64::_rdseed64_step(v) == 1
    }
    #[target_feature(enable = "rdrand")]
    unsafe fn rand(v: &mut u64) -> bool {
        std::arch::x86_64::_rdrand64_step(v) == 1
    }
    let (has_seed, has_rand) = (std::arch::is_x86_feature_detected!("rdseed"), std::arch::is_x86_feature_detected!("rdrand"));
    if !has_seed && !has_rand {
        return;
    }
    let mut words = [0u8; 32];
    for chunk in words.chunks_mut(8) {
        let mut v = 0u64;
        for _ in 0..10 {
            if unsafe { if has_seed { seed(&mut v) } else { rand(&mut v) } } {
                break;
            }
        }
        chunk.copy_from_slice(&v.to_le_bytes());
    }
    feed(h, if has_seed { "rdseed" } else { "rdrand" }, &words);
    wipe(&mut words);
}

#[cfg(not(target_arch = "x86_64"))]
fn hardware(_h: &mut Sha512) {}

/// Every source: the system's generator, the processor's, the clocks, and the process's own state.
fn feed_all(h: &mut Sha512) {
    let mut sys = [0u8; 32];
    let st = unsafe {
        windows::Win32::Security::Cryptography::BCryptGenRandom(None, &mut sys, windows::Win32::Security::Cryptography::BCRYPT_USE_SYSTEM_PREFERRED_RNG)
    };
    // a failed call adds its status, not zeros taken for randomness; the other sources carry the pool then
    feed(h, "bcrypt", if st.0 >= 0 { &sys } else { &[] });
    wipe(&mut sys);
    hardware(h);
    feed_clocks(h);
    // the process: its ids, and two addresses ASLR places differently at every start
    feed(h, "pid", &std::process::id().to_le_bytes());
    feed(h, "tid", &unsafe { windows::Win32::System::Threading::GetCurrentThreadId() }.to_le_bytes());
    let on_heap = Box::new(0u8);
    let on_stack = 0u8;
    feed(h, "heap", &(&*on_heap as *const u8 as usize).to_le_bytes());
    feed(h, "stack", &(&on_stack as *const u8 as usize).to_le_bytes());
    let mut mem = windows::Win32::System::SystemInformation::MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<windows::Win32::System::SystemInformation::MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    if unsafe { windows::Win32::System::SystemInformation::GlobalMemoryStatusEx(&mut mem) }.is_ok() {
        feed(h, "mem", &[mem.ullAvailPhys.to_le_bytes(), mem.ullAvailPageFile.to_le_bytes(), mem.ullAvailVirtual.to_le_bytes()].concat());
    }
}

/// Bitcoin's `MixExtract`: what was fed, the pool and a counter hashed together; half the hash becomes the pool, half is handed
/// back as a key.
fn mix_extract(pool: &mut Pool, mut h: Sha512) -> [u8; 32] {
    h.update(pool.state);
    h.update(pool.counter.to_le_bytes());
    pool.counter = pool.counter.wrapping_add(1);
    let mut out: [u8; 64] = h.finalize().into();
    pool.state.copy_from_slice(&out[..32]);
    let mut key = [0u8; 32];
    key.copy_from_slice(&out[32..]);
    wipe(&mut out);
    key
}

/// ChaCha20's keystream under `key` (nonce zero: a key is never used twice): its first 32 bytes replace `key`, never handed
/// out, the rest fills `out`.
fn stream(key: &mut [u8; 32], out: &mut [u8]) {
    let mut c = ChaCha20::new(&Key::from(*key), &Nonce::from([0u8; 12]));
    let mut next = [0u8; 32];
    c.apply_keystream(&mut next);
    out.fill(0);
    c.apply_keystream(out);
    key.copy_from_slice(&next);
    wipe(&mut next);
}

/// One key from the pool, reseeding it first when due (see the module's HOW).
fn take_key(len: usize) -> [u8; 32] {
    let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
    let first = pool.seeded_at.is_none();
    let due = pool.seeded_at.is_none_or(|t| t.elapsed() >= RESEED_EVERY) || pool.since_seed >= RESEED_BYTES;
    let mut h = Sha512::new();
    if due {
        feed_all(&mut h);
        pool.seeded_at = Some(Instant::now());
        pool.since_seed = 0;
    } else {
        feed_clocks(&mut h);
    }
    if first {
        // two outputs that are equal or all zeros: the generator is broken, and nothing must be handed out from it
        let (mut a, mut b) = (mix_extract(&mut pool, Sha512::new()), mix_extract(&mut pool, Sha512::new()));
        let broken = a == b || a == [0; 32] || b == [0; 32];
        wipe(&mut a);
        wipe(&mut b);
        assert!(!broken, "the random generator failed its start check: it is broken, and nothing is drawn from it");
    }
    pool.since_seed = pool.since_seed.saturating_add(len as u64);
    mix_extract(&mut pool, h)
}

/// `buf` filled with random bytes, any size (one megabyte at a time costs one SHA-512 and ChaCha20's keystream).
pub fn fill(buf: &mut [u8]) {
    let mut key = take_key(buf.len());
    // the keystream is made outside the lock: other threads draw meanwhile
    stream(&mut key, buf);
    wipe(&mut key);
}

/// A random 64-bit number.
pub fn u64() -> u64 {
    let mut b = [0u8; 8];
    fill(&mut b);
    let v = u64::from_le_bytes(b);
    wipe(&mut b);
    v
}

/// A number in `0..n`, every value as likely as the others (a draw past the last whole multiple of `n` is drawn again: a plain
/// modulo would favour the small values). `n` 0 gives 0.
pub fn below(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    let limit = u64::MAX - u64::MAX % n;
    loop {
        let v = u64();
        if v < limit {
            return v % n;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_draws_differ_and_are_never_all_zeros() {
        let (mut a, mut b) = ([0u8; 64], [0u8; 64]);
        fill(&mut a);
        fill(&mut b);
        assert_ne!(a, b);
        assert_ne!(a, [0u8; 64]);
        assert_ne!(b, [0u8; 64]);
    }

    /// 8 MiB: as many ones as zeros, and every byte value about as often as the others (a chi-square over 256 classes; 330 is far
    /// past what a fair source gives, 255 on average).
    #[test]
    fn the_output_is_balanced() {
        let mut buf = vec![0u8; 8 * 1024 * 1024];
        fill(&mut buf);
        let ones: u64 = buf.iter().map(|b| b.count_ones() as u64).sum();
        let ratio = ones as f64 / (buf.len() as f64 * 8.0);
        assert!((0.499..0.501).contains(&ratio), "{ratio}");
        let mut count = [0u64; 256];
        for b in &buf {
            count[*b as usize] += 1;
        }
        let expected = buf.len() as f64 / 256.0;
        for (v, c) in count.iter().enumerate() {
            let r = *c as f64 / expected;
            assert!((0.9..1.1).contains(&r), "byte {v}: {r}");
        }
        let chi: f64 = count.iter().map(|c| (*c as f64 - expected).powi(2) / expected).sum();
        assert!(chi < 330.0, "chi-square {chi}");
    }

    #[test]
    fn a_die_is_fair() {
        let mut faces = [0u32; 6];
        for _ in 0..60_000 {
            faces[below(6) as usize] += 1;
        }
        assert!(faces.iter().all(|f| (9_400..10_600).contains(f)), "{faces:?}");
        assert_eq!(below(0), 0);
        assert_eq!(below(1), 0);
    }

    /// The same key gives the same stream; the key changes after each use, and the next use gives another stream.
    #[test]
    fn the_key_changes_after_each_stream() {
        let (mut k1, mut k2) = ([7u8; 32], [7u8; 32]);
        let (mut a, mut b) = ([0u8; 100], [0u8; 100]);
        stream(&mut k1, &mut a);
        stream(&mut k2, &mut b);
        assert_eq!(a, b, "same key, same stream");
        assert_ne!(k1, [7u8; 32], "the key was replaced");
        let mut c = [0u8; 100];
        stream(&mut k1, &mut c);
        assert_ne!(a, c, "the next key gives another stream");
    }

    /// RFC 8439 section 2.4.2: ChaCha20 is used as the standard says (key 00..1f, nonce 00 00 00 00 00 00 00 4a 00 00 00 00,
    /// block counter 1).
    #[test]
    fn chacha20_matches_rfc_8439() {
        use chacha20::cipher::StreamCipherSeek;
        let key: [u8; 32] = std::array::from_fn(|i| i as u8);
        let nonce = [0, 0, 0, 0, 0, 0, 0, 0x4a, 0, 0, 0, 0];
        let mut c = ChaCha20::new(&Key::from(key), &Nonce::from(nonce));
        c.seek(64u64);
        let mut text = *b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
        c.apply_keystream(&mut text);
        assert_eq!(text[..16], [0x6e, 0x2e, 0x35, 0x9a, 0x25, 0x68, 0xf9, 0x80, 0x41, 0xba, 0x07, 0x28, 0xdd, 0x0d, 0x69, 0x81]);
        assert_eq!(text[text.len() - 4..], [0x5e, 0x42, 0x87, 0x4d], "end of the RFC's ciphertext");
    }

    /// The pool mixes: the same input twice gives two different keys (the counter and the state move on).
    #[test]
    fn the_pool_never_hands_out_the_same_key_twice() {
        let mut p = Pool { state: [0; 32], counter: 0, seeded_at: None, since_seed: 0 };
        let a = mix_extract(&mut p, Sha512::new());
        let b = mix_extract(&mut p, Sha512::new());
        assert_ne!(a, b);
    }

    /// Throughput, printed (run with --nocapture in release to read it).
    #[test]
    fn throughput() {
        let mut buf = vec![0u8; 64 * 1024 * 1024];
        let t = Instant::now();
        for chunk in buf.chunks_mut(1024 * 1024) {
            fill(chunk);
        }
        let s = t.elapsed().as_secs_f64();
        println!(
            "rng: {:.0} MB/s; rdseed {}, rdrand {}",
            64.0 * 1.048_576 / s,
            std::arch::is_x86_feature_detected!("rdseed"),
            std::arch::is_x86_feature_detected!("rdrand")
        );
    }
}
