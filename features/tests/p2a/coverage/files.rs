//! Runner requests and host responses have different owners. Check the
//! opened descriptor as well as the directory entry before accepting bytes.
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::Read;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::time::{Duration, Instant};

use nix::libc::{O_NOFOLLOW, O_NONBLOCK};
use serde_json::Value;

use super::{MISSING, Result, evidence, hex};

pub(super) fn publish(dir: &Path, name: &str, data: Value) -> Result<String> {
    let bytes = serde_json::to_vec(&data).map_err(|_| MISSING)?;
    let partial = dir.join(format!("{name}.partial"));
    evidence::create(&partial, &bytes)?;
    fs::hard_link(&partial, dir.join(name)).map_err(|_| MISSING)?;
    fs::remove_file(partial).map_err(|_| MISSING)?;
    Ok(hex(&bytes))
}

pub(super) fn challenge() -> Result<String> {
    let mut nonce = [0; 32];
    File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut nonce)).map_err(|_| MISSING)?;
    Ok(hex(&nonce))
}

pub(super) fn response(dir: &Path, name: &str) -> Result<Vec<u8>> {
    let path = dir.join(name);
    let started = Instant::now();
    while !path.try_exists().map_err(|_| MISSING)? {
        if started.elapsed() >= Duration::from_secs(5) {
            return Err(MISSING);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    read(&path, true)
}

fn suitable(meta: &Metadata, host: bool) -> bool {
    meta.is_file() && meta.mode() & 0o222 == 0 && meta.nlink() == 1 && (!host || meta.uid() == 0)
}

pub(super) fn read(path: &Path, host: bool) -> Result<Vec<u8>> {
    const LIMIT: u64 = 1 << 20;
    let entry = path.symlink_metadata().map_err(|_| MISSING)?;
    if !suitable(&entry, host) || entry.len() > LIMIT {
        return Err(MISSING);
    }
    let file = OpenOptions::new().read(true).custom_flags(O_NOFOLLOW | O_NONBLOCK)
        .open(path).map_err(|_| MISSING)?;
    let same = |meta: Metadata| {
        suitable(&meta, host) && meta.dev() == entry.dev() && meta.ino() == entry.ino()
            && meta.len() == entry.len() && meta.ctime() == entry.ctime()
            && meta.ctime_nsec() == entry.ctime_nsec()
    };
    if !same(file.metadata().map_err(|_| MISSING)?) {
        return Err(MISSING);
    }
    let mut bytes = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut bytes).map_err(|_| MISSING)?;
    if bytes.len() as u64 != entry.len() || !same(path.symlink_metadata().map_err(|_| MISSING)?)
        || path.canonicalize().map_err(|_| MISSING)? != path
    {
        return Err(MISSING);
    }
    Ok(bytes)
}
