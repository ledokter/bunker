//! "Hide in a picture…" and "Find a hidden file…": a file hidden inside a picture's pixels, behind a password.
//!
//! What makes it stronger than the usual "least significant bit" tools (Stegano, most online ones), which write the message
//! in clear, pixel after pixel, from the top-left corner, by setting the lowest bit:
//!
//! * the hidden bytes are encrypted first (Argon2id, then ChaCha20-Poly1305, RFC 9106 and RFC 8439), and nothing in them is
//!   recognisable: no signature, no header in clear. Without the password the bits read back look like noise, as any
//!   picture's lowest bits do; a wrong password and a picture with nothing in it give the same answer;
//! * the bits are scattered over the picture in an order drawn from the password, never one after the other;
//! * a sample is changed by +1 or -1 at random ("LSB matching") rather than having its lowest bit overwritten: the statistical
//!   tests that find overwritten bits (chi-square, RS, sample pairs) see nothing;
//! * at most one sample in four can carry a bit, so that the change stays a small part of the picture.
//!
//! The picture made is always a PNG (lossless): JPEG's compression would destroy the hidden bits, and so would a messenger or
//! a social network that recompresses what it is sent. It carries no metadata. Fully or partly transparent pixels are left
//! alone (their colour would stand out once made visible).
//!
//! Layout, in the order the bits are read: the 16-byte salt (at positions every reader can find from the picture's size:
//! random bytes, they need no secret), then, at positions drawn from the password, the length (4 bytes, masked) and the
//! encrypted file name and contents with their 16-byte tag.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

const SALT: usize = 16;
const TAG: usize = 16;
const DOMAIN: &[u8] = b"BUNKER stego v1";
/// One sample in this many at most carries a bit.
const SPREAD: usize = 4;

/// The picture formats a file can be hidden in (read: any of them; written: always PNG).
pub fn supported(path: &Path) -> bool {
    let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    matches!(ext.as_str(), "png" | "bmp" | "jpg" | "jpeg" | "tif" | "tiff" | "webp" | "tga" | "qoi" | "pnm" | "ppm")
}

/// How many pixels a picture has (read from its header only), 0 when it is not one.
pub fn pixel_count(path: &Path) -> u64 {
    image::image_dimensions(path).map(|(w, h)| w as u64 * h as u64).unwrap_or(0)
}

struct Cover {
    img: image::RgbaImage,
    /// Whether any pixel is not fully opaque (the PNG made keeps its alpha channel then).
    alpha: bool,
    /// The byte offsets of the samples that may carry a bit (red, green and blue of the fully opaque pixels).
    samples: Vec<u32>,
}

fn load(path: &Path) -> Result<Cover> {
    let dynimg = image::ImageReader::open(path)?.with_guessed_format()?.decode().context("not a picture")?;
    let img = dynimg.to_rgba8();
    let mut alpha = false;
    let mut samples = Vec::with_capacity(img.as_raw().len() / 4 * 3);
    for (i, px) in img.as_raw().chunks_exact(4).enumerate() {
        if px[3] != 255 {
            alpha = true;
            continue;
        }
        let at = (i * 4) as u32;
        samples.extend_from_slice(&[at, at + 1, at + 2]);
    }
    Ok(Cover { img, alpha, samples })
}

/// How many bytes of a file (its name included) the picture can hide.
pub fn capacity(picture: &Path) -> Result<u64> {
    let c = load(picture)?;
    Ok(capacity_of(c.samples.len()) as u64)
}

fn capacity_of(samples: usize) -> usize {
    let bits = samples / SPREAD;
    // the salt, the length and the tag; the name's own 2-byte length is part of what is encrypted
    (bits / 8).saturating_sub(SALT + 4 + TAG + 2)
}

/// The order the samples are used in: a Fisher-Yates shuffle stopped after `upto` places. The first `SALT * 8` places come
/// from `public` (the picture's size), the rest from `secret` (the password), so that the salt can be read before the key is
/// known.
struct Order {
    perm: Vec<u32>,
    done: usize,
}

impl Order {
    fn new(n: usize) -> Self {
        Order { perm: (0..n as u32).collect(), done: 0 }
    }
    fn take(&mut self, rng: &mut ChaCha20Rng, count: usize) -> Result<&[u32]> {
        let n = self.perm.len();
        if self.done + count > n {
            bail!("the picture is too small");
        }
        for i in self.done..self.done + count {
            let j = i + below(rng, (n - i) as u64) as usize;
            self.perm.swap(i, j);
        }
        let from = self.done;
        self.done += count;
        Ok(&self.perm[from..self.done])
    }
}

fn below(rng: &mut ChaCha20Rng, n: u64) -> u64 {
    let limit = u64::MAX - u64::MAX % n;
    loop {
        let v = rng.next_u64();
        if v < limit {
            return v % n;
        }
    }
}

fn public_rng(img: &image::RgbaImage, samples: usize) -> ChaCha20Rng {
    let mut h = Sha256::new();
    h.update(DOMAIN);
    h.update(b" salt places");
    h.update(img.width().to_le_bytes());
    h.update(img.height().to_le_bytes());
    h.update((samples as u64).to_le_bytes());
    ChaCha20Rng::from_seed(h.finalize().into())
}

/// The password stretched with Argon2id (64 MiB, 3 passes): the cipher's key, the seed of the order, the length's mask.
struct Keys {
    cipher: Zeroizing<[u8; 32]>,
    order: Zeroizing<[u8; 32]>,
    mask: [u8; 4],
}

fn keys(password: &str, salt: &[u8]) -> Result<Keys> {
    let params = argon2::Params::new(64 * 1024, 3, 1, Some(68)).map_err(|e| anyhow!("{e}"))?;
    let a = argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
    let mut out = Zeroizing::new([0u8; 68]);
    a.hash_password_into(password.as_bytes(), salt, &mut out[..]).map_err(|e| anyhow!("{e}"))?;
    let mut k = Keys { cipher: Zeroizing::new([0; 32]), order: Zeroizing::new([0; 32]), mask: [0; 4] };
    k.cipher.copy_from_slice(&out[..32]);
    k.order.copy_from_slice(&out[32..64]);
    k.mask.copy_from_slice(&out[64..68]);
    Ok(k)
}

fn aad(len: u32) -> Vec<u8> {
    let mut a = DOMAIN.to_vec();
    a.extend_from_slice(&len.to_le_bytes());
    a
}

fn bits_of(bytes: &[u8]) -> impl Iterator<Item = u8> + '_ {
    bytes.iter().flat_map(|b| (0..8).map(move |i| (b >> (7 - i)) & 1))
}

/// A sample moved to carry `bit` as its lowest bit, by +1 or -1 at random (never past 0 or 255).
fn embed(v: u8, bit: u8, coin: &mut ChaCha20Rng) -> u8 {
    if v & 1 == bit {
        return v;
    }
    match v {
        0 => 1,
        255 => 254,
        _ if coin.next_u32() & 1 == 0 => v - 1,
        _ => v + 1,
    }
}

fn read_bytes(raw: &[u8], places: &[u32]) -> Vec<u8> {
    places.chunks(8).map(|c| c.iter().fold(0u8, |acc, &p| (acc << 1) | (raw[p as usize] & 1))).collect()
}

/// `secret` hidden in `cover` behind `password`, written as the PNG `out`. The file's name goes with it.
pub fn hide(cover: &Path, secret: &Path, password: &str, out: &Path) -> Result<()> {
    let name = secret.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let data = Zeroizing::new(std::fs::read(secret)?);
    hide_bytes(cover, &name, &data, password, out)
}

fn hide_bytes(cover: &Path, name: &str, data: &[u8], password: &str, out: &Path) -> Result<()> {
    if password.is_empty() {
        bail!("the password is empty");
    }
    let Cover { mut img, alpha, samples } = load(cover)?;
    let room = capacity_of(samples.len());
    let name = name.as_bytes();
    let name = &name[..name.len().min(u16::MAX as usize)];
    let need = 2 + name.len() + data.len();
    if need > room {
        bail!(TooBig { need: need as u64, room: room as u64 });
    }
    let mut plain = Zeroizing::new(Vec::with_capacity(need));
    plain.extend_from_slice(&(name.len() as u16).to_le_bytes());
    plain.extend_from_slice(name);
    plain.extend_from_slice(data);

    let mut salt = [0u8; SALT];
    crate::rng::fill(&mut salt);
    let k = keys(password, &salt)?;
    let len = plain.len() as u32;
    let sealed = ChaCha20Poly1305::new(Key::from_slice(&k.cipher[..]))
        .encrypt(Nonce::from_slice(&[0u8; 12]), Payload { msg: &plain, aad: &aad(len) })
        .map_err(|_| anyhow!("encryption failed"))?;
    let mut masked = len.to_le_bytes();
    for (m, k) in masked.iter_mut().zip(k.mask) {
        *m ^= k;
    }

    let mut order = Order::new(samples.len());
    let salt_places: Vec<u32> = order.take(&mut public_rng(&img, samples.len()), SALT * 8)?.to_vec();
    let mut secret_rng = ChaCha20Rng::from_seed(*k.order);
    let body_places: Vec<u32> = order.take(&mut secret_rng, (4 + sealed.len()) * 8)?.to_vec();

    // the +1 or -1 of each change: random, from BUNKER's generator (rng.rs) through a seeded stream (one draw per bit)
    let mut seed = Zeroizing::new([0u8; 32]);
    crate::rng::fill(&mut seed[..]);
    let mut coin = ChaCha20Rng::from_seed(*seed);
    let raw: &mut [u8] = &mut img;
    for (place, bit) in salt_places.iter().zip(bits_of(&salt)) {
        let at = samples[*place as usize] as usize;
        raw[at] = embed(raw[at], bit, &mut coin);
    }
    for (place, bit) in body_places.iter().zip(bits_of(&masked).chain(bits_of(&sealed))) {
        let at = samples[*place as usize] as usize;
        raw[at] = embed(raw[at], bit, &mut coin);
    }
    write_png(&img, alpha, out)
}

fn write_png(img: &image::RgbaImage, alpha: bool, out: &Path) -> Result<()> {
    let tmp = out.with_extension("png.part");
    let r = (|| -> Result<()> {
        let file = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
        let enc = image::codecs::png::PngEncoder::new_with_quality(
            file,
            image::codecs::png::CompressionType::Best,
            image::codecs::png::FilterType::Adaptive,
        );
        if alpha {
            image::ImageEncoder::write_image(enc, img.as_raw(), img.width(), img.height(), image::ExtendedColorType::Rgba8)?;
        } else {
            let rgb: Vec<u8> = img.as_raw().chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
            image::ImageEncoder::write_image(enc, &rgb, img.width(), img.height(), image::ExtendedColorType::Rgb8)?;
        }
        Ok(())
    })();
    if let Err(e) = r {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    std::fs::rename(&tmp, out)?;
    Ok(())
}

/// The file hidden in `picture`, as (its name, its contents). `NotFound` when the password is wrong or nothing is hidden: the
/// two cannot be told apart, by design.
pub fn reveal(picture: &Path, password: &str) -> Result<(String, Zeroizing<Vec<u8>>)> {
    let Cover { img, samples, .. } = load(picture)?;
    let raw: &[u8] = &img;
    let room = capacity_of(samples.len());
    let mut order = Order::new(samples.len());
    let salt_places = order.take(&mut public_rng(&img, samples.len()), SALT * 8).map_err(|_| NotFound)?.to_vec();
    let salt = read_bytes(raw, &salt_places.iter().map(|p| samples[*p as usize]).collect::<Vec<_>>());
    let k = keys(password, &salt)?;
    let mut secret_rng = ChaCha20Rng::from_seed(*k.order);
    let at = |places: &[u32]| places.iter().map(|p| samples[*p as usize]).collect::<Vec<_>>();
    let len_places = order.take(&mut secret_rng, 32).map_err(|_| NotFound)?.to_vec();
    let mut len = [0u8; 4];
    len.copy_from_slice(&read_bytes(raw, &at(&len_places)));
    for (m, k) in len.iter_mut().zip(k.mask) {
        *m ^= k;
    }
    let len = u32::from_le_bytes(len);
    if len < 2 || len as usize > room {
        bail!(NotFound);
    }
    let body_places = order.take(&mut secret_rng, (len as usize + TAG) * 8).map_err(|_| NotFound)?.to_vec();
    let sealed = read_bytes(raw, &at(&body_places));
    let plain = Zeroizing::new(
        ChaCha20Poly1305::new(Key::from_slice(&k.cipher[..]))
            .decrypt(Nonce::from_slice(&[0u8; 12]), Payload { msg: &sealed, aad: &aad(len) })
            .map_err(|_| NotFound)?,
    );
    let name_len = u16::from_le_bytes([plain[0], plain[1]]) as usize;
    if 2 + name_len > plain.len() {
        bail!(NotFound);
    }
    let name = String::from_utf8_lossy(&plain[2..2 + name_len]).into_owned();
    Ok((name, Zeroizing::new(plain[2 + name_len..].to_vec())))
}

/// Reveals into `dir` (a name not taken yet, the hidden file's own name kept when it is free). The path written.
pub fn reveal_to(picture: &Path, password: &str, dir: &Path) -> Result<PathBuf> {
    let (name, data) = reveal(picture, password)?;
    // the name came from the picture: no folder part, nothing Windows refuses
    let clean: String = name.chars().map(|c| if r#"\/:*?"<>|"#.contains(c) || c.is_control() { '_' } else { c }).collect();
    let clean = clean.trim().trim_matches('.').to_string();
    let clean = if clean.is_empty() { "hidden".to_string() } else { clean };
    let path = free_name(dir, &clean);
    std::fs::write(&path, &data[..])?;
    Ok(path)
}

/// `dir\name`, or `dir\stem (2).ext`, `(3)`… when it is taken.
pub fn free_name(dir: &Path, name: &str) -> PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let p = Path::new(name);
    let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    (2..).map(|i| dir.join(format!("{stem} ({i}){ext}"))).find(|p| !p.exists()).unwrap()
}

/// Nothing found: a wrong password, or no file hidden in the picture.
#[derive(Debug, thiserror::Error)]
#[error("nothing found: the password is wrong, or nothing is hidden in this picture")]
pub struct NotFound;

/// The file does not fit in the picture.
#[derive(Debug, thiserror::Error)]
#[error("the file needs {need} bytes; this picture can hide {room}")]
pub struct TooBig {
    pub need: u64,
    pub room: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(what: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rf-stego-{what}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A noisy picture, as a photo is (a flat one would show the change more, but works the same).
    fn picture(path: &Path, w: u32, h: u32) {
        let mut s = 12345u32;
        let img = image::RgbImage::from_fn(w, h, |x, y| {
            s = s.wrapping_mul(1103515245).wrapping_add(12345);
            let n = (s >> 16) as u8 % 9;
            image::Rgb([(x * 2) as u8 ^ n, (y * 3) as u8 ^ n, ((x + y) as u8).wrapping_add(n)])
        });
        img.save(path).unwrap();
    }

    #[test]
    fn a_file_comes_back_with_its_name() {
        let d = dir("back");
        picture(&d.join("cover.png"), 200, 150);
        let secret = d.join("notes secrètes.txt");
        std::fs::write(&secret, b"rendez-vous a 18 h").unwrap();
        hide(&d.join("cover.png"), &secret, "correct horse", &d.join("out.png")).unwrap();
        let (name, data) = reveal(&d.join("out.png"), "correct horse").unwrap();
        assert_eq!(name, "notes secrètes.txt");
        assert_eq!(&data[..], b"rendez-vous a 18 h");
        let back = reveal_to(&d.join("out.png"), "correct horse", &d).unwrap();
        assert_eq!(back.file_name().unwrap().to_string_lossy(), "notes secrètes (2).txt");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_wrong_password_and_an_empty_picture_say_the_same() {
        let d = dir("wrong");
        picture(&d.join("cover.png"), 120, 120);
        hide_bytes(&d.join("cover.png"), "a", b"secret", "right", &d.join("out.png")).unwrap();
        assert!(reveal(&d.join("out.png"), "wrong").unwrap_err().is::<NotFound>());
        assert!(reveal(&d.join("cover.png"), "right").unwrap_err().is::<NotFound>());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn no_sample_moves_by_more_than_one_and_few_move() {
        let d = dir("change");
        picture(&d.join("cover.png"), 160, 160);
        hide_bytes(&d.join("cover.png"), "x.bin", &[7u8; 300], "pw", &d.join("out.png")).unwrap();
        let a = image::open(d.join("cover.png")).unwrap().to_rgb8();
        let b = image::open(d.join("out.png")).unwrap().to_rgb8();
        let mut changed = 0;
        for (x, y) in a.as_raw().iter().zip(b.as_raw()) {
            assert!((*x as i16 - *y as i16).abs() <= 1);
            changed += (x != y) as usize;
        }
        // about half of the bits carried differ from what was there; the carriers are at most a quarter of the samples
        assert!(changed < a.as_raw().len() / 8, "{changed}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn too_big_is_said_with_the_room() {
        let d = dir("big");
        picture(&d.join("cover.png"), 40, 40);
        let room = capacity(&d.join("cover.png")).unwrap();
        let e = hide_bytes(&d.join("cover.png"), "", &vec![1u8; room as usize + 1], "pw", &d.join("out.png")).unwrap_err();
        assert_eq!(e.downcast_ref::<TooBig>().unwrap().room, room);
        hide_bytes(&d.join("cover.png"), "", &vec![1u8; room as usize - 2], "pw", &d.join("out.png")).unwrap();
        let _ = std::fs::remove_dir_all(&d);
    }
}
