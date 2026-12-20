//! The install's cache salt: 16 random bytes made once and sent on every
//! engine request.

use std::fs;
use std::io;
use std::path::Path;

use crate::error::Error;
use crate::home::{create_dir, io_error, write_temp};

/// The salt's file name inside the home directory.
const SALT_FILE: &str = "install-salt";
/// The salt's size in bytes.
const SALT_BYTES: usize = 16;

/// The salt of `home`, created on first use. It is never zero.
pub(crate) fn load_or_create(home: &Path) -> Result<u128, Error> {
    let path = home.join(SALT_FILE);
    match fs::read(&path) {
        Ok(bytes) => parse(&path, &bytes),
        Err(error) if error.kind() == io::ErrorKind::NotFound => create(home, &path),
        Err(error) => Err(io_error("read", &path, &error)),
    }
}

/// The salt a file holds. A file of another size, or of zeros, is refused and
/// left alone: replacing it would silently change every cache key.
fn parse(path: &Path, bytes: &[u8]) -> Result<u128, Error> {
    let salt = <[u8; SALT_BYTES]>::try_from(bytes)
        .map(u128::from_le_bytes)
        .unwrap_or(0);
    if salt == 0 {
        return Err(Error::Start {
            message: format!(
                "{} must hold {SALT_BYTES} bytes that are not all zero; remove it to make a new salt",
                path.display()
            ),
        });
    }
    Ok(salt)
}

/// Makes a new salt and stores it, unless another process stored one first,
/// in which case that one is used.
fn create(home: &Path, path: &Path) -> Result<u128, Error> {
    create_dir(home).map_err(|error| io_error("create", home, &error))?;
    let mut bytes = [0u8; SALT_BYTES];
    while u128::from_le_bytes(bytes) == 0 {
        rand::fill(&mut bytes[..]);
    }
    let temp = write_temp(path, &bytes).map_err(|error| io_error("write", path, &error))?;
    // A hard link fails where the name exists, so the first writer wins and a
    // reader never sees part of a salt.
    let linked = fs::hard_link(&temp, path);
    let _ = fs::remove_file(&temp);
    match linked {
        Ok(()) => {
            tracing::info!("install salt created");
            Ok(u128::from_le_bytes(bytes))
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            let stored = fs::read(path).map_err(|error| io_error("read", path, &error))?;
            parse(path, &stored)
        }
        Err(error) => Err(io_error("write", path, &error)),
    }
}
