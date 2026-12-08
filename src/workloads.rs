use std::{fs, io, path::Path};
use crate::error;

pub const TIERS: [usize; 6] = [100, 1_000, 10_000, 50_000, 100_000, 1_000_000];
pub const FAMILIES: [&str; 3] = ["integer", "generic", "macro"];
const INPUT: u64 = 12345;

fn step(x: u64, i: usize) -> u64 {
    x.rotate_left((i % 63 + 1) as u32).wrapping_mul(6364136223846793005).wrapping_add(i as u64)
}

pub fn source(family: &str, loc: usize) -> io::Result<(String, u64)> {
    if !TIERS.contains(&loc) || !FAMILIES.contains(&family) {
        return Err(error("unknown workload family or LOC tier"));
    }
    let mut lines: Vec<String> = Vec::new();
    match family {
        "integer" => {},
        "generic" => {
            lines.push("trait Mix { fn mix(self, n: u32, k: u64) -> u64; }".into());
            lines.push("impl Mix for u64 { #[inline(always)] fn mix(self,n:u32,k:u64)->u64 { self.rotate_left(n).wrapping_mul(6364136223846793005).wrapping_add(k) } }".into());
        },
        "macro" => lines.push("macro_rules! mix { ($x:expr,$n:expr,$k:expr) => { $x.rotate_left($n).wrapping_mul(6364136223846793005).wrapping_add($k) }; }".into()),
        _ => unreachable!(),
    }
    lines.push("fn main() {".into());
    lines.push("    let mut x: u64 = std::env::args().nth(1).unwrap().parse().unwrap();".into());
    // Chunk into functions to avoid one enormous compiler IR body.
    let remaining = loc - lines.len() - 2;
    let mut chunks = Vec::new();
    let mut budget = remaining;
    while budget >= 4 {
        let count = (budget - 3).min(128);
        chunks.push(count);
        budget -= count + 3; // call, declaration, closing return
    }
    // Remainder statements run in main; every line is meaningful.
    let mut i = 1usize;
    for _ in 0..budget {
        lines.push(statement(family, i)); i += 1;
    }
    for n in 0..chunks.len() { lines.push(format!("    x = chunk_{n}(x);")); }
    lines.push("    println!(\"{}\", x);".into());
    lines.push("}".into());
    for (n, count) in chunks.into_iter().enumerate() {
        lines.push(format!("#[inline(never)] fn chunk_{n}(mut x: u64) -> u64 {{"));
        for _ in 0..count { lines.push(statement(family, i)); i += 1; }
        lines.push("    x }".into());
    }
    assert_eq!(lines.len(), loc);
    let expected = (1..i).fold(INPUT, step);
    Ok((lines.join("\n") + "\n", expected))
}

fn statement(family: &str, i: usize) -> String {
    let n = i % 63 + 1;
    match family {
        "integer" => format!("    x = x.rotate_left({n}).wrapping_mul(6364136223846793005).wrapping_add({i});"),
        "generic" => format!("    x = Mix::mix(x, {n}, {i});"),
        "macro" => format!("    x = mix!(x, {n}, {i});"),
        _ => unreachable!(),
    }
}

pub fn generate(root: &Path, family: &str, loc: usize) -> io::Result<()> {
    if loc == 1_000_000 && std::env::var("FERROVIA_ALLOW_1M").as_deref() != Ok("1") {
        return Err(error("million-line tier requires explicit feasibility approval"));
    }
    let (src, expected) = source(family, loc)?;
    fs::create_dir(root)?;
    fs::create_dir(root.join("src"))?;
    fs::write(root.join("Cargo.toml"), crate::MANIFEST)?;
    fs::write(root.join("Cargo.lock"), crate::LOCK)?;
    fs::write(root.join("src/main.rs"), &src)?;
    fs::write(root.join("workload.tsv"), format!("family\t{family}\nrequested_loc\t{loc}\nactual_loc\t{}\nsource_bytes\t{}\ninput\t{INPUT}\nexpected\t{expected}\n",src.lines().count(),src.len()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizes_and_determinism() {
        for family in FAMILIES {
            for loc in TIERS.into_iter().filter(|n| *n <= 100_000) {
                let (s, expected) = source(family, loc).unwrap();
                assert_eq!(s.lines().count(), loc);
                assert_eq!((s, expected), source(family, loc).unwrap());
            }
        }
    }
    #[test]
    fn invalid_workloads() {
        assert!(source("unknown", 100).is_err());
        assert!(source("integer", 99).is_err());
    }
}
