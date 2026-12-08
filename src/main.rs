mod adapters;
mod orchestration;
mod schedule;
mod resources;
mod provenance;
mod workloads;

use std::{env, fs, io, path::Path, process::{Command, Output}, time::Instant};

const MANIFEST: &str = "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n";
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n";
const INPUT: u64 = 12345;
const STEPS: usize = 64;

fn expected(mut x: u64, delta: u64) -> u64 {
    for i in 1..=STEPS as u64 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(i + delta);
    }
    x
}

fn fixture(delta: u64) -> String {
    let mut src = String::from("fn main() {\n    let mut x: u64 = std::env::args().nth(1).unwrap().parse().unwrap();\n");
    for i in 1..=STEPS {
        src.push_str(&format!("    x = x.wrapping_mul(6364136223846793005).wrapping_add({});\n", i as u64 + if i == STEPS { delta } else { 0 }));
    }
    src.push_str("    println!(\"{}\", x);\n}\n");
    src
}

fn expected_edit(delta: u64) -> u64 {
    expected(INPUT, 0).wrapping_add(delta)
}

fn error(msg: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::Other, msg.into())
}

fn record(path: &Path, name: &str, out: &Output) -> io::Result<()> {
    fs::write(path.join(format!("{name}.stdout")), &out.stdout)?;
    fs::write(path.join(format!("{name}.stderr")), &out.stderr)?;
    fs::write(path.join(format!("{name}.exit")), format!("{}\n", out.status))?;
    if !out.status.success() {
        return Err(error(format!("{name} failed: {}", out.status)));
    }
    Ok(())
}

fn smoke(dir: &Path) -> io::Result<()> {
    let parent = dir.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    fs::create_dir(dir)?; // Never overwrite an existing run.
    let dir = dir.canonicalize()?;
    let work = dir.join("fixture");
    let target = dir.join("build");
    fs::create_dir_all(work.join("src"))?;
    fs::write(work.join("Cargo.toml"), MANIFEST)?;
    fs::write(work.join("Cargo.lock"), LOCK)?;
    fs::write(work.join("src/main.rs"), fixture(0))?;
    fs::write(dir.join("status"), "running\n")?;
    let result = (|| {
        for (name, tool, args) in [
            ("cargo-version", "cargo", &["--version"][..]),
            ("rustc-version", "rustc", &["-vV"][..]),
        ] {
            record(&dir, name, &Command::new(tool).args(args).output()?)?;
        }
        let mut csv = String::from("scenario,wall_ns,binary_bytes,correct\n");
        fs::write(dir.join("measurements.csv"), &csv)?;
        for (scenario, delta) in [("cold-target", 0), ("no-change", 0), ("leaf-edit", 1)] {
            if delta != 0 {
                fs::write(work.join("src/main.rs"), fixture(delta))?;
            }
            let start = Instant::now();
            let out = Command::new("cargo")
                .current_dir(&work)
                .args(["build", "--locked", "--offline", "--target-dir"])
                .arg(&target)
                .env_remove("RUSTC_WRAPPER")
                .env_remove("RUSTC_WORKSPACE_WRAPPER")
                .env_remove("RUSTFLAGS")
                .env_remove("CARGO_ENCODED_RUSTFLAGS")
                .output()?;
            let elapsed = start.elapsed().as_nanos();
            record(&dir, scenario, &out)?;
            let binary = target.join("debug/fixture");
            let bytes = fs::metadata(&binary)?.len();
            let run = Command::new(binary).arg(INPUT.to_string()).output()?;
            record(&dir, &format!("{scenario}-check"), &run)?;
            let correct = String::from_utf8_lossy(&run.stdout).trim() == expected_edit(delta).to_string();
            csv.push_str(&format!("{scenario},{elapsed},{bytes},{correct}\n"));
            fs::write(dir.join("measurements.csv"), &csv)?;
            if !correct {
                return Err(error(format!("{scenario}: incorrect executable output")));
            }
        }
        Ok(())
    })();
    fs::write(dir.join("status"), if result.is_ok() { "passed\n" } else { "failed\n" })?;
    result
}

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [mode] if mode == "matrix" => { adapters::print_matrix(); Ok(()) },
        [mode, tools, dir, cargo, rustc, mbx, sccache, rustup, rest @ ..] if mode == "adapter-smoke" || mode == "cold" => {
            let paths = adapters::Paths {
                cargo: cargo.into(), rustc: rustc.into(), mbx: mbx.into(),
                forge: Path::new(tools).join("forge/bin/forge"),
                sccache: sccache.into(), rustup_home: rustup.into(),
                rust_version: "1.100.1".into(),
                path: std::env::join_paths([Path::new(cargo).parent().ok_or_else(|| error("cargo path"))?, Path::new("/usr/bin"), Path::new("/bin")]).map_err(|e| error(e.to_string()))?,
            };
            match (mode.to_str(), rest) {
                (Some("adapter-smoke"), []) => orchestration::run(&paths, Path::new(tools), Path::new(dir)),
                (Some("cold"), [family, loc, profile]) => orchestration::cold(&paths, Path::new(tools), Path::new(dir),
                    family.to_str().ok_or_else(|| error("invalid family"))?,
                    loc.to_str().and_then(|s| s.parse().ok()).ok_or_else(|| error("invalid LOC"))?,
                    adapters::Profile::parse(profile.to_str().unwrap_or(""))?),
                _ => Err(error("cold requires family LOC profile after tool paths")),
            }
        },
        [mode, family, loc, dir] if mode == "generate" => {
            let family = family.to_str().ok_or_else(|| error("invalid family"))?;
            let loc = loc.to_str().and_then(|v| v.parse().ok()).ok_or_else(|| error("invalid LOC"))?;
            workloads::generate(Path::new(dir), family, loc)
        },
        [mode, dir] if mode == "smoke" => smoke(Path::new(dir)),
        _ => Err(error("usage: ferrovia smoke NEW_RUN_DIRECTORY")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generator_is_deterministic() {
        assert_eq!(fixture(0), fixture(0));
        assert!(fixture(0).starts_with("fn main()"));
        assert!(!fixture(0).contains("mod adapters"));
        let a = fixture(0);
        let b = fixture(1);
        assert_eq!(a.lines().zip(b.lines()).filter(|(x,y)| x != y).count(), 1);
    }
    #[test]
    fn edit_changes_checksum() {
        assert_ne!(expected_edit(0), expected_edit(1));
        assert_eq!(expected_edit(1), expected_edit(0).wrapping_add(1));
    }
}
