use crate::{adapters::{Paths, Tool}, error, record};
use std::{fs, io::{self, Write}, path::Path, process::Command, time::Instant};

pub fn run(paths: &Paths, provisioned: &Path, root: &Path) -> io::Result<()> {
    if std::env::var("CI").as_deref() != Ok("true") {
        return Err(error("adapter smoke currently restricted to isolated CI runners"));
    }
    fs::create_dir(root)?;
    let root = root.canonicalize()?;
    let mut csv = fs::File::create(root.join("measurements.csv"))?;
    writeln!(csv, "tool,scenario,wall_ns,binary_bytes,correct")?;
    fs::write(root.join("status"), "running\n")?;
    let result = (|| {
        for tool in Tool::ALL {
            let d = root.join(tool.id());
            for sub in ["home", "cargo", "cache", "fixture/src", "fixture/math/src"] {
                fs::create_dir_all(d.join(sub))?;
            }
            fs::write(d.join("fixture/Cargo.toml"), "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[dependencies]\nmath={path=\"math\"}\n[workspace]\n")?;
            fs::write(d.join("fixture/math/Cargo.toml"), "[package]\nname=\"math\"\nversion=\"0.1.0\"\nedition=\"2021\"\n")?;
            fs::write(d.join("fixture/src/main.rs"), "fn main(){let x:u64=std::env::args().nth(1).unwrap().parse().unwrap();println!(\"{}\",math::ferrovia_backend_probe(x));}\n")?;
            let math = d.join("fixture/math/src/lib.rs");
            fs::write(&math, source(3))?;
            if matches!(tool, Tool::Forge | Tool::ForgeLlvm) {
                let copy = Command::new("/usr/bin/cp").args(["-a"]).arg(provisioned.join("forge")).arg(d.join("forge")).output()?;
                record(&d, "provision", &copy)?;
            }
            let make = || paths.command(tool, &d, 2);
            let mut lock = paths.command(Tool::Cargo, &d, 2)?;
            record(&d, "lock", &lock.args(["generate-lockfile", "--offline"]).output()?)?;
            if tool == Tool::Sccache {
                // Use the same isolated environment as the Cargo adapter.
                let mut c = cache_cmd(paths, &d)?;
                record(&d, "cache-start", &c.arg("--start-server").output()?)?;
            }
            let trials = (|| {
                for scenario in ["cold", "warm", "edit", "fresh"] {
                    if scenario == "edit" { fs::write(&math, source(4))?; }
                    let target = d.join(if scenario == "fresh" { "fresh-target" } else { "target" });
                    let mut cmd = make()?;
                    cmd.args(tool.build_args(&target, 2));
                    let start = Instant::now();
                    let out = cmd.output()?;
                    let elapsed = start.elapsed().as_nanos();
                    record(&d, scenario, &out)?;
                    let binary = target.join("debug/fixture");
                    let bytes = fs::metadata(&binary)?.len();
                    let check = Command::new(binary).arg("5").output()?;
                    record(&d, &format!("{scenario}-check"), &check)?;
                    let correct = String::from_utf8_lossy(&check.stdout).trim() ==
                        if matches!(scenario, "cold" | "warm") { "38" } else { "39" };
                    writeln!(csv, "{},{scenario},{elapsed},{bytes},{correct}", tool.id())?;
                    csv.sync_all()?;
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
            fs::write(d.join("status"), "passed\n")?;
        }
        Ok(())
    })();
    fs::write(root.join("status"), if result.is_ok() {"passed\n"} else {"failed\n"})?;
    result
}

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
