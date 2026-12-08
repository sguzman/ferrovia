use std::{io, path::Path, process::{Command, Output}, fs};

#[derive(Debug)]
pub struct Usage {
    pub user_seconds: f64,
    pub system_seconds: f64,
    pub max_rss_kib: u64,
}

impl Usage {
    pub fn parse(text: &str) -> io::Result<Self> {
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid GNU time resource record");
        let fields: Vec<_> = text.trim().split('\t').collect();
        if fields.len() != 3 { return Err(invalid()); }
        let user_seconds: f64 = fields[0].parse().map_err(|_| invalid())?;
        let system_seconds: f64 = fields[1].parse().map_err(|_| invalid())?;
        let max_rss_kib: u64 = fields[2].parse().map_err(|_| invalid())?;
        if !user_seconds.is_finite() || !system_seconds.is_finite() || user_seconds < 0.0 || system_seconds < 0.0 { return Err(invalid()); }
        Ok(Self { user_seconds, system_seconds, max_rss_kib })
    }
}

// GNU time measures its waited-for descendants, not pre-existing cache daemons.
// Maximum RSS is not the simultaneous aggregate memory of the process tree.
pub fn time_program() -> io::Result<std::path::PathBuf> {
    if let Some(path) = std::env::var_os("FERROVIA_TIME") {
        let path = std::path::PathBuf::from(path);
        if path.is_absolute() && path.is_file() { return Ok(path); }
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "FERROVIA_TIME must be an absolute executable path"));
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join("time");
        if candidate.is_absolute() && candidate.is_file() { return Ok(candidate); }
    }
    Err(io::Error::new(io::ErrorKind::NotFound, "GNU time not found; enter the pinned Nix QA shell"))
}

pub fn timed(cmd: &Command, report: &Path) -> io::Result<Output> {
    let mut wrapper = Command::new(time_program()?);
    wrapper.env_clear();
    for (k, v) in cmd.get_envs() {
        if let Some(v) = v { wrapper.env(k, v); }
    }
    wrapper.env("LC_ALL", "C");
    if let Some(dir) = cmd.get_current_dir() { wrapper.current_dir(dir); }
    wrapper.args(["-f", "%U\t%S\t%M", "-o"]).arg(report).arg("--")
        .arg(cmd.get_program()).args(cmd.get_args());
    wrapper.output()
}

pub fn read(report: &Path) -> io::Result<Usage> {
    Usage::parse(&fs::read_to_string(report)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_usage() {
        let u = Usage::parse("0.12\t0.03\t4096\n").unwrap();
        assert_eq!(u.user_seconds, 0.12);
        assert_eq!(u.system_seconds, 0.03);
        assert_eq!(u.max_rss_kib, 4096);
        for bad in ["", "NaN\t0\t1", "-1\t0\t1", "1\t2", "1\t2\t-1", "1\t2\t3\t4"] {
            assert!(Usage::parse(bad).is_err());
        }
    }
}
