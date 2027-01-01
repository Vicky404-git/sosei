use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::time::{SystemTime, UNIX_EPOCH};

struct TestDir(PathBuf);

impl TestDir {
    fn new(label: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sosei-test-{label}-{}-{nanos}",
            process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sosei(work_dir: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_sosei"));
    cmd.current_dir(work_dir)
        .env("HOME", work_dir)
        .env("USERPROFILE", work_dir);
    cmd
}

#[test]
fn init_add_list_remove_workflow() {
    let dir = TestDir::new("crud");

    // 1. init creates ~/.config/sosei/sosei.toml when no local manifest exists
    let out = sosei(&dir.0).arg("init").output().unwrap();
    assert!(out.status.success());
    let global_manifest = dir.0.join(".config").join("sosei").join("sosei.toml");
    assert!(global_manifest.exists());

    // 2. add (shorthand with .git, bare name, owner/repo)
    assert!(sosei(&dir.0).args(["add", "SOZO.git"]).status().unwrap().success());
    assert!(sosei(&dir.0).args(["add", "Clanka"]).status().unwrap().success());
    assert!(sosei(&dir.0)
        .args(["add", "rust-lang/rustlings"])
        .status()
        .unwrap()
        .success());

    // 3. list shows all 5 repos
    let list_out = sosei(&dir.0).arg("list").output().unwrap();
    let stdout = String::from_utf8_lossy(&list_out.stdout);
    assert!(stdout.contains("Repositories (5):"));
    assert!(stdout.contains("https://github.com/Vicky404-git/SOZO.git"));
    assert!(stdout.contains("https://github.com/Vicky404-git/Clanka.git"));
    assert!(stdout.contains("https://github.com/rust-lang/rustlings.git"));

    // 4. remove
    assert!(sosei(&dir.0)
        .args(["remove", "rustlings"])
        .status()
        .unwrap()
        .success());

    let list_after = sosei(&dir.0).arg("list").output().unwrap();
    let stdout_after = String::from_utf8_lossy(&list_after.stdout);
    assert!(stdout_after.contains("Repositories (4):"));
    assert!(!stdout_after.contains("rustlings"));
}

#[test]
fn sync_clones_and_pulls_local_git_repo() {
    let dir = TestDir::new("sync");
    let bare_repo = dir.0.join("origin.git");
    let seed_repo = dir.0.join("seed");
    let workspace = dir.0.join("ws");

    // Create a local bare repo with one commit so `git clone` and `git pull` work offline
    assert!(Command::new("git")
        .args(["init", "--bare"])
        .arg(&bare_repo)
        .status()
        .unwrap()
        .success());

    assert!(Command::new("git")
        .arg("clone")
        .arg(&bare_repo)
        .arg(&seed_repo)
        .status()
        .unwrap()
        .success());

    fs::write(seed_repo.join("hello.txt"), "sosei").unwrap();
    for args in [
        vec!["config", "user.email", "test@sosei.local"],
        vec!["config", "user.name", "Sosei Test"],
        vec!["add", "."],
        vec!["commit", "-m", "init"],
        vec!["push", "origin", "HEAD"],
    ] {
        assert!(Command::new("git")
            .current_dir(&seed_repo)
            .args(&args)
            .status()
            .unwrap()
            .success());
    }

    // Write a manifest pointing at our local bare repo
    let manifest = format!(
        "workspace_dir = \"{}\"\n\n[[repos]]\nname = \"demo\"\nurl = \"{}\"\n",
        workspace.to_string_lossy().replace('\\', "/"),
        bare_repo.to_string_lossy().replace('\\', "/")
    );
    fs::write(dir.0.join("sosei.toml"), manifest).unwrap();

    // First sync -> clones
    let first = sosei(&dir.0).arg("sync").output().unwrap();
    assert!(first.status.success());
    assert!(String::from_utf8_lossy(&first.stdout).contains("[clone] demo"));
    assert!(workspace.join("demo").join("hello.txt").exists());

    // Second sync -> pulls
    let second = sosei(&dir.0).arg("sync").output().unwrap();
    assert!(second.status.success());
    assert!(String::from_utf8_lossy(&second.stdout).contains("[pull]  demo"));
}

#[test]
fn help_and_unknown_command_exit_codes() {
    let dir = TestDir::new("cli");

    let help = sosei(&dir.0).arg("help").output().unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("Usage:"));

    let bad = sosei(&dir.0).arg("not-a-command").output().unwrap();
    assert!(!bad.status.success());
}
