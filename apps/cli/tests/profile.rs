#![cfg(target_os = "linux")]

use std::{
    fs,
    os::unix::fs::symlink,
    path::PathBuf,
    process::{Command, Output},
};

use serde_json::Value;

struct Workspace(PathBuf);

impl Workspace {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "void-cli-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_void"));
        command.env("XDG_DATA_HOME", &self.0).arg("--json");
        command
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command().args(args).output().unwrap()
    }

    fn json(&self, args: &[&str]) -> Value {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn persists_metadata_and_reopens_database_between_commands() {
    let workspace = Workspace::new();
    let name = "QA's Chromium; $(exit 3)";
    let profile = workspace.json(&[
        "profile",
        "create",
        name,
        "chromium",
        "Browser smoke checks",
    ]);
    let id = profile["id"].as_str().unwrap();
    assert_eq!(profile["name"], name);
    assert_eq!(
        workspace.json(&["profile", "inspect", id])["engine"],
        "chromium"
    );
    assert_eq!(
        workspace.json(&["profile", "update", id, "New name", "firefox"])["name"],
        "New name"
    );
    assert_eq!(
        workspace.json(&["profile", "archive", id])["archived"],
        true
    );
    assert_eq!(
        workspace.json(&["profile", "restore", id])["archived"],
        false
    );
    let copy = workspace.json(&["profile", "clone", id]);
    assert_ne!(copy["id"], id);
    assert_eq!(copy["name"], "New name (copy)");
    assert_eq!(
        workspace
            .json(&["profile", "list"])
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(workspace.json(&["doctor"])["sqlite"], true);
}

#[test]
fn concurrent_first_run_creates_both_profiles() {
    let workspace = Workspace::new();
    let mut first = workspace
        .command()
        .args(["profile", "create", "One", "firefox"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let other = workspace.run(&["profile", "create", "Two", "chromium"]);
    assert!(first.wait().unwrap().success());
    assert!(
        other.status.success(),
        "{}",
        String::from_utf8_lossy(&other.stderr)
    );
    assert_eq!(
        workspace
            .json(&["profile", "list"])
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn rejects_invalid_ids_names_and_symlink_data_root() {
    let workspace = Workspace::new();
    assert_eq!(
        workspace
            .run(&["profile", "inspect", "../../host"])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(
        workspace
            .run(&["profile", "create", "   ", "firefox"])
            .status
            .code(),
        Some(1)
    );
    let workspace = Workspace::new();
    let base = Workspace::new();
    symlink(&base.0, workspace.0.join("void-sandbox-manager")).unwrap();
    assert_eq!(workspace.run(&["profile", "list"]).status.code(), Some(1));
    assert!(fs::read_dir(&base.0).unwrap().next().is_none());
}

#[test]
fn reports_unavailable_executable_without_running_it() {
    let workspace = Workspace::new();
    let output = workspace
        .command()
        .env("VOID_FIREFOX", "relative/firefox")
        .args(["engine", "list"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let engines: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(engines[1]["available"], false);
}
