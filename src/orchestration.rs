use crate::{adapters::{Paths, Tool}, error, record, schedule, resources, provenance};
use std::{fs, io::{self, Write}, path::Path, process::Command, time::Instant};

pub fn run(paths: &Paths, provisioned: &Path, root: &Path) -> io::Result<()> {
    execute(paths, provisioned, root, None)
}

pub fn cold(paths: &Paths, provisioned: &Path, root: &Path, family: &str, loc: usize, profile: crate::adapters::Profile) -> io::Result<()> {
    if loc == 1_000_000 { return Err(error("million-line benchmark not enabled pending feasibility")); }
    let (source, expected) = crate::workloads::source(family, loc)?;
    execute(paths, provisioned, root, Some((family, loc, profile, source, expected)))
}

fn execute(paths: &Paths, provisioned: &Path, root: &Path, cold: Option<(&str, usize, crate::adapters::Profile, String, u64)>) -> io::Result<()> {
    let scenarios: &[&str] = if cold.is_some() { &["cold"] } else { &["cold","warm","edit","fresh"] };
    let profile = cold.as_ref().map(|c| c.2).unwrap_or(crate::adapters::Profile::Debug);
    if std::env::var("CI").as_deref() != Ok("true") && std::env::var("FERROVIA_LOCAL_QA").as_deref() != Ok("1") {
        return Err(error("explicit local QA opt-in required"));
    }
    let blocks: usize = std::env::var("FERROVIA_BLOCKS").unwrap_or_else(|_| "1".into()).parse().map_err(|_| error("invalid block count"))?;
    let seed: u64 = std::env::var("FERROVIA_SEED").unwrap_or_else(|_| "42".into()).parse().map_err(|_| error("invalid seed"))?;
    if !(1..=20).contains(&blocks) { return Err(error("block count must be 1..=20")); }
    let resume = std::env::var("FERROVIA_RESUME").as_deref() == Ok("1");
    let pause_after = std::env::var("FERROVIA_PAUSE_AFTER").ok().map(|v| v.parse::<usize>().map_err(|_| error("invalid pause count"))).transpose()?;
    let identity = provenance::capture(paths, provisioned)?;
    if !resume { fs::create_dir(root)?; }
    let plan = format!("schema\t3\npolicy\tmatched-dev-v1\njobs\t2\nseed\t{seed}\nblocks\t{blocks}\ncommit\t{}\n", std::env::var("FERROVIA_COMMIT").or_else(|_| std::env::var("GITHUB_SHA")).map_err(|_| error("source commit required"))?);
    let plan = if let Some((family, loc, profile, _, expected)) = &cold { format!("{}campaign\tC02\nfamily\t{family}\nloc\t{loc}\nprofile\t{}\nexpected\t{expected}\n", plan.replace("matched-dev-v1", if profile.name() == "release" { "matched-release-v1" } else { "matched-dev-v1" }), profile.name()) } else { plan };
    let root = root.canonicalize()?;
    if resume {
        if fs::read_to_string(root.join("plan.tsv"))? != plan { return Err(error("resume plan mismatch")); }
        if fs::read_to_string(root.join("status"))?.trim() == "passed" { return Err(error("completed run is immutable")); }
    } else { fs::write(root.join("plan.tsv"), &plan)?; }
    if resume {
        if fs::read_to_string(root.join("provenance.tsv"))? != identity { return Err(error("resume provenance mismatch")); }
    } else { fs::write(root.join("provenance.tsv"), &identity)?; }
    // Exclusive lock is never silently removed after a crash. Operator must
    // verify no surviving processes before removing it on an isolated runner.
    let lock_path = root.join("run.lock");
    let _lock = fs::OpenOptions::new().write(true).create_new(true).open(&lock_path)?;
    let _guard = LockGuard(lock_path);
    let mut csv = fs::File::create(root.join("measurements.csv"))?;
    writeln!(csv, "block,position,tool,scenario,wall_ns,binary_bytes,user_cpu_s,system_cpu_s,max_rss_kib,correct")?;

    let mut order_file = fs::File::create(root.join("order.tsv"))?;
    writeln!(order_file, "block\tposition\ttool")?;
    for block in 0..blocks {
        for (position, tool) in schedule::order(seed, block).into_iter().enumerate() {
            writeln!(order_file, "{block}\t{position}\t{}", tool.id())?;
        }
    }
    order_file.sync_all()?;
    fs::write(root.join("status"), "running\n")?;
    let mut completed = 0usize;
    let result = (|| {
        for block in 0..blocks {
          let block_root = root.join(format!("block-{block:03}"));
          fs::create_dir_all(&block_root)?;
          for (position, tool) in schedule::order(seed, block).into_iter().enumerate() {
            let d = block_root.join(tool.id());
            if d.exists() {
                if fs::read_to_string(d.join("status")).unwrap_or_default().trim() == "passed" {
                    let rows = fs::read_to_string(d.join("rows.csv"))?;
                    if rows.lines().count() != scenarios.len() || !rows.lines().zip(scenarios.iter().copied()).all(|(row, scenario)| row.starts_with(&format!("{block},{position},{},{scenario},", tool.id())) && row.ends_with(",true")) { return Err(error("invalid completed cell")); }
                    csv.write_all(rows.as_bytes())?;
                    csv.sync_all()?;
                    completed += 1;
                    continue;
                }
                // Preserve incomplete evidence; repeat entire cell with fresh caches.
                let mut n = 0;
                loop {
                    let archive = block_root.join(format!("{}-interrupted-{n}", tool.id()));
                    if !archive.exists() { fs::rename(&d, archive)?; break; }
                    n += 1;
                }
            }
            fs::create_dir(&d)?;
            let mut rows = fs::File::create(d.join("rows.csv"))?;
            for sub in ["home", "cargo", "cache", "fixture/src", "fixture/math/src"] {
                fs::create_dir_all(d.join(sub))?;
            }
            fs::write(d.join("fixture/Cargo.toml"), "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[dependencies]\nmath={path=\"math\"}\n[workspace]\n")?;
            fs::write(d.join("fixture/math/Cargo.toml"), "[package]\nname=\"math\"\nversion=\"0.1.0\"\nedition=\"2021\"\n")?;
            fs::write(d.join("fixture/src/main.rs"), "fn main(){let x:u64=std::env::args().nth(1).unwrap().parse().unwrap();println!(\"{}\",math::ferrovia_backend_probe(x));}\n")?;
            let math = d.join("fixture/math/src/lib.rs");
            fs::write(&math, source(3))?;
            if let Some((_, _, _, src, _)) = &cold {
                fs::write(d.join("fixture/Cargo.toml"), crate::MANIFEST)?;
                fs::write(d.join("fixture/src/main.rs"), src)?;
                fs::remove_dir_all(d.join("fixture/math"))?;
            }
            if matches!(tool, Tool::Forge | Tool::ForgeLlvm) {
                let copy = Command::new("cp").args(["-a"]).arg(provisioned.join("forge")).arg(d.join("forge")).output()?;
                record(&d, "provision", &copy)?;
            }
            let make = || paths.command(tool, &d, 2);
            let mut lock = paths.command(Tool::Cargo, &d, 2)?;
            record(&d, "lock", &lock.args(["generate-lockfile", "--offline"]).output()?)?;
            if tool == Tool::Sccache {
                if d.join("sccache.sock").exists() { return Err(error("unexpected existing cache socket")); }
                // Use the same isolated environment as the Cargo adapter.
                let mut c = cache_cmd(paths, &d)?;
                record(&d, "cache-start", &c.arg("--start-server").output()?)?;
                if !d.join("sccache.sock").exists() { return Err(error("private sccache socket missing")); }
            }
            let trials = (|| {
                for &scenario in scenarios {
                    if scenario == "edit" { fs::write(&math, source(4))?; }
                    let target = d.join(if scenario == "fresh" { "fresh-target" } else { "target" });
                    let mut cmd = make()?;
                    cmd.args(tool.build_args(&target, 2));
                    profile.apply(&mut cmd);
                    eprintln!("[block {}/{}] {}: {scenario}", block + 1, blocks, tool.id());
                    let report = d.join(format!("{scenario}.usage.tsv"));
                    let start = Instant::now();
                    let out = resources::timed(&cmd, &report)?;
                    let elapsed = start.elapsed().as_nanos();
                    record(&d, scenario, &out)?;
                    if tool == Tool::Forge || tool == Tool::ForgeLlvm {
                        let stderr = String::from_utf8_lossy(&out.stderr);
                        if stderr.lines().any(|line| line.contains("forge: warning:")) {
                            return Err(error("Forge warning requires backend review"));
                        }
                    }
                    let usage = resources::read(&report)?;
                    let binary = target.join(profile.name()).join("fixture");
                    let bytes = fs::metadata(&binary)?.len();
                    let check = Command::new(binary).arg(if cold.is_some() { "12345" } else { "5" }).output()?;
                    record(&d, &format!("{scenario}-check"), &check)?;
                    let expected = if let Some(c) = &cold { c.4.to_string() } else if matches!(scenario, "cold" | "warm") { "38".into() } else { "39".into() };
                    let correct = String::from_utf8_lossy(&check.stdout).trim() == expected;
                    writeln!(rows, "{block},{position},{},{scenario},{elapsed},{bytes},{},{},{},{correct}", tool.id(), usage.user_seconds, usage.system_seconds, usage.max_rss_kib)?;
                    rows.sync_all()?;
                    if !correct { return Err(error("incorrect fixture result")); }
                }
                Ok(())
            })();
            if tool == Tool::Sccache {
                let stats = cache_cmd(paths, &d)?.arg("--show-stats").output();
                let stop = cache_cmd(paths, &d)?.arg("--stop-server").output();
                trials?;
                record(&d, "cache-stats", &stats?)?;
                record(&d, "cache-stop", &stop?)?;
            } else { trials?; }
            rows.sync_all()?;
            fs::write(d.join("status.tmp"), "passed\n")?;
            fs::rename(d.join("status.tmp"), d.join("status"))?;
            csv.write_all(&fs::read(d.join("rows.csv"))?)?;
            csv.sync_all()?;
            completed += 1;
            if pause_after == Some(completed) { return Err(error("requested validation pause")); }
          }
        }
        Ok(())
    })();
    fs::write(root.join("status"), if result.is_ok() {"passed\n"} else {"failed\n"})?;
    result
}

struct LockGuard(std::path::PathBuf);
impl Drop for LockGuard { fn drop(&mut self) { let _ = fs::remove_file(&self.0); } }

fn source(delta: u64) -> String {
    format!("#[inline(never)] pub fn ferrovia_backend_probe(x:u64)->u64{{x.wrapping_mul(7).wrapping_add({delta})}}\n")
}

fn cache_cmd(paths: &Paths, root: &Path) -> io::Result<Command> {
    let base = paths.command(Tool::Sccache, root, 2)?;
    let mut c = Command::new(&paths.sccache);
    c.env_clear().current_dir(root.join("fixture"));
    for (k, v) in base.get_envs() {
        if let Some(v) = v { c.env(k, v); }
    }
    Ok(c)
}
