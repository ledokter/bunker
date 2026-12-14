//! "Encrypt with a password (OpenPGP)…" and "Decrypt…": files encrypted in the OpenPGP format (RFC 4880 / RFC 9580), the one
//! GnuPG, Gpg4win's Kleopatra and every PGP program read. Pure Rust (rpgp): nothing to install.
//!
//! What is written is what `gpg --symmetric --cipher-algo AES256` writes: a session key under the password (iterated and
//! salted SHA-256, the highest count), the data in a SEIPD v1 packet (AES-256, with its integrity check), the file's name
//! inside. GnuPG 2.2 and 2.4 decrypt it with `gpg -d`, Kleopatra with a double click. The newer RFC 9580 forms (SEIPD v2,
//! Argon2) are read but not written: GnuPG does not read them yet.
//!
//! Checked both ways against GnuPG 2.4.9 (its binary and its armoured output, compressed as it compresses by default).
//!
//! Decrypting reads any password-encrypted message, binary or armoured (".asc"), compressed or not. A message encrypted to
//! someone's public key needs their private key, which stays in GnuPG: Kleopatra decrypts it.

use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use pgp::composed::{Message, MessageBuilder};
use pgp::crypto::hash::HashAlgorithm;
use pgp::crypto::sym::SymmetricKeyAlgorithm;
use pgp::types::{Password, StringToKey};
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::SeedableRng;
use zeroize::Zeroizing;

/// The extension written, and the ones read back.
pub const EXT: &str = "gpg";

pub fn is_encrypted_name(path: &Path) -> bool {
    let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    matches!(ext.as_str(), "gpg" | "pgp" | "asc")
}

/// rpgp's random numbers: a ChaCha20 stream seeded from BUNKER's generator (rng.rs).
fn rng() -> ChaCha20Rng {
    let mut seed = Zeroizing::new([0u8; 32]);
    crate::rng::fill(&mut seed[..]);
    ChaCha20Rng::from_seed(*seed)
}

/// `src` encrypted under `password` into `out` (written beside, as `.part`, then renamed: never half a file).
pub fn encrypt_file(src: &Path, password: &str, out: &Path) -> Result<()> {
    if password.is_empty() {
        bail!("the password is empty");
    }
    let mut rng = rng();
    let mut b = MessageBuilder::from_file(src).seipd_v1(&mut rng, SymmetricKeyAlgorithm::AES256);
    // the highest count (65 011 712 bytes hashed per try): GnuPG's own default is calibrated near it
    b.encrypt_with_password(StringToKey::new_iterated(&mut rng, HashAlgorithm::Sha256, 255), &Password::from(password))?;
    let part = part_of(out);
    if let Err(e) = b.to_file(&mut rng, &part) {
        let _ = std::fs::remove_file(&part);
        return Err(e.into());
    }
    std::fs::rename(&part, out)?;
    Ok(())
}

/// Where `src` is written encrypted: `name.ext.gpg` beside it, or `name.ext (2).gpg`… when that is taken.
pub fn encrypted_path(src: &Path) -> PathBuf {
    let dir = src.parent().unwrap_or(Path::new("."));
    let name = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let first = dir.join(format!("{name}.{EXT}"));
    if !first.exists() {
        return first;
    }
    (2..).map(|i| dir.join(format!("{name} ({i}).{EXT}"))).find(|p| !p.exists()).unwrap()
}

fn part_of(out: &Path) -> PathBuf {
    let mut s = out.as_os_str().to_owned();
    s.push(".part");
    PathBuf::from(s)
}

/// `src` decrypted with `password` into `dir`, under the name the message carries (the encrypted file's own name without
/// ".gpg" when it carries none). The path written.
pub fn decrypt_file(src: &Path, password: &str, dir: &Path) -> Result<PathBuf> {
    // binary or armoured: rpgp tells them apart
    let (msg, _) = Message::from_reader(BufReader::new(std::fs::File::open(src)?))?;
    if !msg.is_encrypted() {
        bail!(NotEncrypted);
    }
    let msg = msg.decrypt_with_password(&Password::from(password)).map_err(|_| WrongPassword)?;
    let mut msg = if msg.is_compressed() { msg.decompress()? } else { msg };
    let carried = msg
        .literal_data_header()
        .ok()
        .flatten()
        .map(|h| String::from_utf8_lossy(h.file_name()).into_owned())
        .unwrap_or_default();
    let fallback = src.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "decrypted".into());
    // the name came from the message: no folder part, nothing Windows refuses
    let clean: String = carried.chars().map(|c| if r#"\/:*?"<>|"#.contains(c) || c.is_control() { '_' } else { c }).collect();
    let clean = clean.trim().trim_matches('.').to_string();
    let name = if clean.is_empty() || clean == "_CONSOLE" { fallback } else { clean };
    let out = crate::stego::free_name(dir, &name);
    let part = part_of(&out);
    let r = (|| -> Result<()> {
        let mut w = std::io::BufWriter::new(std::fs::File::create(&part)?);
        // the integrity check (MDC) is verified when the end is read: an error here means the file was changed
        std::io::copy(&mut msg, &mut w).map_err(|_| WrongPassword)?;
        w.flush()?;
        Ok(())
    })();
    if let Err(e) = r {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    std::fs::rename(&part, &out)?;
    Ok(out)
}

/// The password does not open the message (or it was encrypted to a public key, or it was altered).
#[derive(Debug, thiserror::Error)]
#[error("the password is wrong, the file was changed, or it was encrypted to a key (decrypt it with Kleopatra)")]
pub struct WrongPassword;

/// Not an encrypted OpenPGP message (a key, a signature, or something else).
#[derive(Debug, thiserror::Error)]
#[error("this file is not an encrypted OpenPGP message")]
pub struct NotEncrypted;

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(what: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rf-openpgp-{what}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_file_goes_and_comes_back_with_its_name() {
        let d = dir("round");
        let src = d.join("rapport.pdf");
        std::fs::write(&src, b"%PDF-1.7 not really").unwrap();
        let enc = encrypted_path(&src);
        assert_eq!(enc.file_name().unwrap(), "rapport.pdf.gpg");
        encrypt_file(&src, "mot de passe", &enc).unwrap();
        let raw = std::fs::read(&enc).unwrap();
        assert!(!raw.windows(6).any(|w| w == b"not re"));
        let out_dir = d.join("out");
        std::fs::create_dir_all(&out_dir).unwrap();
        let back = decrypt_file(&enc, "mot de passe", &out_dir).unwrap();
        assert_eq!(back, out_dir.join("rapport.pdf"));
        assert_eq!(std::fs::read(&back).unwrap(), b"%PDF-1.7 not really");
        assert!(decrypt_file(&enc, "autre", &out_dir).unwrap_err().is::<WrongPassword>());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_plain_file_is_not_taken_for_a_message() {
        let d = dir("plain");
        std::fs::write(d.join("x.gpg"), b"hello").unwrap();
        assert!(decrypt_file(&d.join("x.gpg"), "pw", &d).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
