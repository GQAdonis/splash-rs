//! Unconfined MEDIA-1 control. Only read the host's fixed fixture and
//! connect to its IPv4 loopback listener. Report the source port privately.
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::os::unix::fs::MetadataExt;
use std::process::ExitCode;
use std::time::Duration;

fn baseline() -> Option<()> {
    let mut args = std::env::args().skip(1);
    let suffix = args.next()?;
    let port = args.next()?.parse::<u16>().ok()?;
    if args.next().is_some() || port == 0 || suffix.len() != 6
        || !suffix.bytes().all(|c| c.is_ascii_alphanumeric())
    {
        return None;
    }
    let root = std::path::PathBuf::from(format!("/private/tmp/rustysplash-{suffix}"));
    let directory = root.symlink_metadata().ok()?;
    if !directory.is_dir() || directory.mode() & 0o777 != 0o700 {
        return None;
    }
    let path = root.join("denied-sentinel.txt");
    let metadata = path.symlink_metadata().ok()?;
    if !metadata.is_file() || metadata.nlink() != 1 || metadata.len() != 7 {
        return None;
    }
    let mut bytes = [0; 7];
    std::fs::File::open(path).ok()?.read_exact(&mut bytes).ok()?;
    if &bytes != b"MEDIA-1" {
        return None;
    }
    let address = (Ipv4Addr::LOCALHOST, port).into();
    let connection = TcpStream::connect_timeout(&address, Duration::from_secs(1)).ok()?;
    let source = connection.local_addr().ok()?.port();
    std::io::stdout().write_all(&source.to_le_bytes()).ok()
}

fn main() -> ExitCode {
    if baseline().is_some() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
