use std::{io, process::Command, path::Path};
use crate::{adapters::Paths, error};

pub fn capture(paths: &Paths) -> io::Result<String> {
    let mut result = String::new();
    for (label, path) in [
        ("cargo", paths.cargo.as_path()), ("rustc", paths.rustc.as_path()),
        ("mbx", paths.mbx.as_path()), ("forge", paths.forge.as_path()),
        ("sccache", paths.sccache.as_path()), ("time", Path::new("/usr/bin/time")),
    ] {
        let out = Command::new("/usr/bin/sha256sum").arg(path).output()?;
        if !out.status.success() { return Err(error(format!("hash failed: {label}"))); }
        let hash = String::from_utf8_lossy(&out.stdout).split_whitespace().next().unwrap_or("").to_owned();
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) { return Err(error("invalid hash")); }
        result.push_str(&format!("{label}\t{hash}\n"));
    }
    let out = Command::new(&paths.rustc).arg("-vV").output()?;
    if !out.status.success() { return Err(error("rustc version probe failed")); }
    let version = String::from_utf8_lossy(&out.stdout);
    if !version.lines().any(|l| l == format!("release: {}", paths.rust_version)) { return Err(error("rustc release mismatch")); }
    result.push_str(&format!("rustc-version\t{}\n", version.trim().replace('\n', ";")));
    let out = Command::new("/usr/bin/uname").args(["-s","-r","-m"]).output()?;
    if !out.status.success() { return Err(error("uname failed")); }
    result.push_str(&format!("kernel\t{}\n", String::from_utf8_lossy(&out.stdout).trim()));
    // Boot ID prevents cross-reboot resume; do not publish the raw identifier.
    let out = Command::new("/usr/bin/sha256sum").arg("/proc/sys/kernel/random/boot_id").output()?;
    if !out.status.success() { return Err(error("boot identity unavailable")); }
    result.push_str(&format!("boot-sha256\t{}\n", String::from_utf8_lossy(&out.stdout).split_whitespace().next().unwrap_or("")));
    Ok(result)
}
