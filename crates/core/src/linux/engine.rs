use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

use serde::Serialize;

use crate::{Engine, Error, Result};

#[derive(Serialize)]
pub struct EngineInfo {
    engine: Engine,
    available: bool,
    profile_data_isolation: bool,
    managed_process: bool,
}

pub fn inventory() -> [EngineInfo; 2] {
    [Engine::Chromium, Engine::Firefox].map(|engine| {
        let available = executable(engine).is_ok();
        EngineInfo {
            engine,
            available,
            profile_data_isolation: available,
            managed_process: available,
        }
    })
}

fn executable(engine: Engine) -> Result<PathBuf> {
    let (override_key, candidates): (_, &[&str]) = match engine {
        Engine::Chromium => (
            "VOID_CHROMIUM",
            &[
                "/usr/bin/chromium",
                "/usr/bin/chromium-browser",
                "/usr/bin/google-chrome",
                "/opt/google/chrome/google-chrome",
            ],
        ),
        Engine::Firefox => (
            "VOID_FIREFOX",
            &["/usr/bin/firefox", "/usr/bin/firefox-esr"],
        ),
    };
    let valid = |path: &Path| {
        path.is_absolute()
            && fs::metadata(path)
                .is_ok_and(|info| info.is_file() && info.permissions().mode() & 0o111 != 0)
    };
    if let Some(path) = env::var_os(override_key).map(PathBuf::from) {
        return valid(&path)
            .then_some(path)
            .ok_or(Error::EngineMissing(engine));
    }
    candidates
        .iter()
        .map(PathBuf::from)
        .find(|path| valid(path))
        .ok_or(Error::EngineMissing(engine))
}

pub fn command(engine: Engine, profile: &Path) -> Result<Command> {
    let mut command = Command::new(executable(engine)?);
    // Browser-specific directories keep engine changes from reusing an incompatible data layout.
    let directory = profile.join(engine.to_string());
    super::private_dir(&directory)?;
    match engine {
        Engine::Chromium => {
            let mut data_dir = std::ffi::OsString::from("--user-data-dir=");
            data_dir.push(&directory);
            command
                .arg(data_dir)
                .arg("--no-first-run")
                .arg("--no-default-browser-check");
            if env::var_os("WAYLAND_DISPLAY").is_some() {
                command.arg("--ozone-platform=wayland");
            }
        }
        Engine::Firefox => {
            for (key, subpath) in [("XDG_CACHE_HOME", "cache"), ("XDG_CONFIG_HOME", "config")] {
                let target = profile.join(subpath);
                super::private_dir(&target)?;
                command.env(key, target);
            }
            command
                .args(["--no-remote", "--new-instance", "--profile"])
                .arg(directory);
        }
    }
    command.arg("about:blank");
    Ok(command)
}
