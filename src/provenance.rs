use std::{io, process::Command, path::Path};
use crate::{adapters::Paths, error, resources};

fn tree_digest(root: &Path) -> io::Result<String> {
    // Stable relative paths, file contents and symlink targets; no timestamps.
    let out = Command::new("bash").args(["-euo", "pipefail", "-c",
        "cd \"$1\"; { find . -type f -print0 | LC_ALL=C sort -z | xargs -0 -r sha256sum; find . -type l -printf '%p %l\\n' | LC_ALL=C sort; } | sha256sum",
        "ferrovia-tree",]).arg(root).output()?;
    if !out.status.success() { return Err(error("tree fingerprint failed")); }
    Ok(String::from_utf8_lossy(&out.stdout).split_whitespace().next().unwrap_or("").to_owned())
}

pub fn capture(paths: &Paths, provisioned: &Path) -> io::Result<String> {
    let mut result = String::new();
    let time = resources::time_program()?;
    for (label, path) in [
        ("cargo", paths.cargo.as_path()), ("rustc", paths.rustc.as_path()),
        ("mbx", paths.mbx.as_path()), ("forge", paths.forge.as_path()),
        ("sccache", paths.sccache.as_path()), ("time", time.as_path()),
    ] {
        let out = Command::new("sha256sum").arg(path).output()?;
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
    let sysroot = Command::new(&paths.rustc).args(["--print", "sysroot"]).output()?;
    if !sysroot.status.success() { return Err(error("sysroot probe failed")); }
    let sysroot = String::from_utf8_lossy(&sysroot.stdout);
    result.push_str(&format!("sysroot-tree\t{}\n", tree_digest(Path::new(sysroot.trim()))?));
    result.push_str(&format!("forge-tree\t{}\n", tree_digest(&provisioned.join("forge"))?));
    let out = Command::new("uname").args(["-s","-r","-m"]).output()?;
    if !out.status.success() { return Err(error("uname failed")); }
    result.push_str(&format!("kernel\t{}\n", String::from_utf8_lossy(&out.stdout).trim()));
    // Boot ID prevents cross-reboot resume; do not publish the raw identifier.
    let out = Command::new("sha256sum").arg("/proc/sys/kernel/random/boot_id").output()?;
    if !out.status.success() { return Err(error("boot identity unavailable")); }
    result.push_str(&format!("boot-sha256\t{}\n", String::from_utf8_lossy(&out.stdout).split_whitespace().next().unwrap_or("")));
    Ok(result)
}
