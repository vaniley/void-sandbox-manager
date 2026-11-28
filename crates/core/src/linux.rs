mod engine;
mod runtime;
mod storage;

use std::{
    env,
    fs::{self, DirBuilder},
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Value, json};

use crate::{Error, ProfileId, ProfileInput, Request, Result};

pub fn dispatch(request: Request) -> Result<Value> {
    let root = data_root()?;
    let db = storage::Store::open(&root)?;
    let answer = match request {
        Request::List {} => json!(db.list()?),
        Request::Inspect { id } => json!(db.inspect(&id)?),
        Request::Create { mut input } => {
            input.validate()?;
            json!(db.create(input)?)
        }
        Request::Update { id, mut input } => {
            input.validate()?;
            let _lease = runtime::lease(&root, &id)?;
            let existing = db.require(&id)?;
            if existing.last_launch.is_some() && existing.engine != input.engine {
                return Err(Error::Invalid(
                    "The engine is fixed once a profile has been launched. Create a new profile for another engine",
                ));
            }
            db.update(&id, input)?;
            let profile = db.require(&id)?;
            json!(profile)
        }
        Request::Clone { id } => {
            let source = db.inspect(&id)?;
            let name = source.name.chars().take(73).collect::<String>() + " (copy)";
            json!(db.create(ProfileInput {
                name,
                engine: source.engine,
                description: source.description
            })?)
        }
        Request::Archive { id, archived } => {
            let _lease = runtime::lease(&root, &id)?;
            db.archive(&id, archived)?;
            let profile = db.require(&id)?;
            json!(profile)
        }
        Request::Start { id } => {
            runtime::start(&id)?;
            json!(db.inspect(&id)?)
        }
        Request::Stop { id } => {
            db.require(&id)?;
            runtime::stop(&root, &id)?;
            json!(db.inspect(&id)?)
        }
        Request::Engines {} => json!(engine::inventory()),
        Request::Preferences {} => json!(db.preferences()?),
        Request::SavePreferences { preferences } => {
            db.save_preferences(&preferences)?;
            json!(preferences)
        }
        Request::Doctor {} => json!({
            "version": env!("CARGO_PKG_VERSION"),
            "platform": env::consts::OS,
            "architecture": env::consts::ARCH,
            "sqlite": db.check()?,
            "wayland": env::var_os("WAYLAND_DISPLAY").is_some(),
            "x11": env::var_os("DISPLAY").is_some(),
            "isolation": "profile_data_and_managed_processes",
            "network": "host",
            "engines": engine::inventory(),
        }),
    };
    Ok(answer)
}

pub fn run_worker(value: String) -> Result<()> {
    runtime::supervise(&ProfileId::try_from(value)?, &data_root()?)
}

fn data_root() -> Result<PathBuf> {
    if unsafe { libc::geteuid() } == 0 {
        return Err(Error::Invalid("Run VOID as a regular user"));
    }
    let base = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .map(|home| home.join(".local/share"))
        })
        .ok_or(Error::Invalid(
            "Configure an absolute XDG_DATA_HOME or HOME",
        ))?;
    let root = base.join("void-sandbox-manager");
    private_dir(&root)?;
    Ok(root)
}

fn private_dir(path: &Path) -> Result<()> {
    DirBuilder::new().recursive(true).mode(0o700).create(path)?;
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_dir()
        || metadata.uid() != unsafe { libc::geteuid() }
        || metadata.mode() & 0o077 != 0
    {
        return Err(Error::Invalid(
            "VOID data directories must be private, owned by you and must not be symlinks",
        ));
    }
    Ok(())
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn new_id() -> Result<ProfileId> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| Error::Invalid("System randomness is unavailable"))?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let mut id = String::with_capacity(36);
    use std::fmt::Write;
    for (index, byte) in bytes.iter().enumerate() {
        if [4, 6, 8, 10].contains(&index) {
            id.push('-');
        }
        write!(id, "{byte:02x}").expect("writing to a String cannot fail");
    }
    ProfileId::try_from(id)
}
