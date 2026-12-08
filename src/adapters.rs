use std::{io, path::{Path, PathBuf}, process::Command};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Cargo,
    Sccache,
    Mbx,
    Forge,
    ForgeLlvm,
}

impl Tool {
    pub const ALL: [Self; 5] = [Self::Cargo, Self::Sccache, Self::Mbx, Self::Forge, Self::ForgeLlvm];

    pub fn id(self) -> &'static str {
        match self {
            Self::Cargo => "T01",
            Self::Sccache => "T02",
            Self::Mbx => "T03",
            Self::Forge => "T04",
            Self::ForgeLlvm => "T05",
        }
    }

    pub fn driver(self) -> &'static str {
        match self {
            Self::Cargo | Self::Sccache => "cargo",
            Self::Mbx => "mbx",
            Self::Forge | Self::ForgeLlvm => "forge",
        }
    }

    pub fn build_args(self, target: &Path, jobs: usize) -> Vec<std::ffi::OsString> {
        let mut args: Vec<std::ffi::OsString> = ["build", "--locked", "--offline", "--jobs"]
            .into_iter().map(Into::into).collect();
        args.push(jobs.to_string().into());
        args.push("--target-dir".into());
        args.push(target.as_os_str().to_owned());
        args.push("-vv".into());
        if self == Self::ForgeLlvm { args.push("--llvm".into()); }
        args
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile { Debug, Release }

impl Profile {
    pub fn parse(s: &str) -> io::Result<Self> {
        match s {
            "debug" => Ok(Self::Debug),
            "release" => Ok(Self::Release),
            _ => Err(io::Error::new(io::ErrorKind::InvalidInput, "expected debug or release")),
        }
    }
    pub fn name(self) -> &'static str {
        match self { Self::Debug => "debug", Self::Release => "release" }
    }
    pub fn apply(self, cmd: &mut Command) {
        if self == Self::Release {
            cmd.arg("--release")
                .env("CARGO_PROFILE_RELEASE_OPT_LEVEL", "3")
                .env("CARGO_PROFILE_RELEASE_DEBUG", "0")
                .env("CARGO_PROFILE_RELEASE_LTO", "false")
                .env("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "16")
                .env("CARGO_PROFILE_RELEASE_PANIC", "unwind")
                .env("CARGO_PROFILE_RELEASE_STRIP", "none")
                .env("CARGO_PROFILE_RELEASE_INCREMENTAL", "false");
        }
    }
}

pub struct Paths {
    pub cargo: PathBuf,
    pub rustc: PathBuf,
    pub mbx: PathBuf,
    pub forge: PathBuf,
    pub sccache: PathBuf,
    pub rustup_home: PathBuf,
    pub rust_version: String,
    pub path: std::ffi::OsString,
}

impl Paths {
    // The caller must provision fresh directories, including the Forge home
    // and its verified plugin, before constructing a command.
    pub fn command(&self, tool: Tool, root: &Path, jobs: usize) -> io::Result<Command> {
        if !root.is_absolute() || jobs == 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "absolute root and positive job count required"));
        }
        for p in [&self.cargo, &self.rustc, &self.mbx, &self.forge, &self.sccache, &self.rustup_home] {
            if !p.is_absolute() {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "absolute tool paths required"));
            }
        }
        let mut c = Command::new(match tool {
            Tool::Cargo | Tool::Sccache => &self.cargo,
            Tool::Mbx => &self.mbx,
            Tool::Forge | Tool::ForgeLlvm => &self.forge,
        });
        c.env_clear()
            .current_dir(root.join("fixture"))
            .env("HOME", root.join("home"))
            .env("XDG_CACHE_HOME", root.join("cache"))
            .env("CARGO_HOME", root.join("cargo"))
            .env("RUSTUP_HOME", &self.rustup_home)
            .env("RUSTUP_TOOLCHAIN", &self.rust_version)
            .env("PATH", &self.path)
            .env("RUSTC", &self.rustc)
            .env("CARGO", &self.cargo)
            .env("CARGO_NET_OFFLINE", "true")
            .env("CARGO_INCREMENTAL", "0")
            .env("CARGO_PROFILE_DEV_OPT_LEVEL", "0")
            .env("CARGO_PROFILE_DEV_DEBUG", "2")
            .env("CARGO_PROFILE_DEV_LTO", "false")
            .env("CARGO_PROFILE_DEV_CODEGEN_UNITS", "16")
            .env("CARGO_PROFILE_DEV_PANIC", "unwind")
            .env("CARGO_PROFILE_DEV_STRIP", "none")
            .env("LANG", "C.UTF-8");
        match tool {
            Tool::Cargo => {},
            Tool::Sccache => {
                c.env("RUSTC_WRAPPER", &self.sccache)
                    .env("SCCACHE_DIR", root.join("cache/sccache"))
                    .env("SCCACHE_SERVER_UDS", root.join("sccache.sock"));
            },
            Tool::Mbx => {
                c.env("MBX_CACHE_DIR", root.join("cache/mbx"))
                    .env("MBX_SHARED_INCREMENTAL", "0");
            },
            Tool::Forge | Tool::ForgeLlvm => {
                c.env("FORGE_HOME", root.join("forge"))
                    .env("FORGE_STORE", root.join("cache/forge"))
                    .env("FORGE_OFFLINE", "1")
                    .env("FORGE_CARGO", &self.cargo)
                    .env("FORGE_RUSTC", &self.rustc)
                    .env("FORGE_VERBOSE", "1")
                    .env("FORGE_THREADS", "1")
                    .env("FORGE_CODEGEN_THREADS", "1")
                    .env("FORGE_LTO", "0");
            }
        }
        Ok(c)
    }
}

pub fn print_matrix() {
    for tool in Tool::ALL {
        println!("{}\t{}\t{}", tool.id(), tool.driver(),
            if tool == Tool::ForgeLlvm { "--llvm" } else { "-" });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_llvm_mode_has_flag() {
        for tool in Tool::ALL {
            let args = tool.build_args(Path::new("/tmp/target"), 2);
            assert_eq!(args.iter().any(|a| a == "--llvm"), tool == Tool::ForgeLlvm);
            assert!(args.iter().any(|a| a == "--offline"));
        }
    }
    #[test]
    fn isolated_command_contract() {
        let p = Paths {
            cargo: "/tools/cargo".into(), rustc: "/tools/rustc".into(),
            mbx: "/tools/mbx".into(), forge: "/tools/forge".into(),
            sccache: "/tools/sccache".into(), rustup_home: "/tools/rustup".into(),
            rust_version: "1.100.1".into(), path: "/usr/bin:/bin".into(),
        };
        for tool in Tool::ALL {
            let root = Path::new("/run/test").join(tool.id());
            let c = p.command(tool, &root, 2).unwrap();
            let vars: std::collections::BTreeMap<_,_> = c.get_envs().collect();
            assert_eq!(vars.get(std::ffi::OsStr::new("HOME")).unwrap().unwrap(), root.join("home").as_os_str());
            assert_eq!(vars.contains_key(std::ffi::OsStr::new("RUSTC_WRAPPER")), tool == Tool::Sccache);
            assert_eq!(vars.contains_key(std::ffi::OsStr::new("FORGE_STORE")), matches!(tool, Tool::Forge | Tool::ForgeLlvm));
        }
        assert!(p.command(Tool::Cargo, Path::new("relative"), 2).is_err());
        assert!(p.command(Tool::Cargo, Path::new("/run/test"), 0).is_err());
    }
}
