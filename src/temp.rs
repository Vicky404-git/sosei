use crate::manifest::Manifest;
use crate::sync;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

/// RAII guard: deletes the temporary directory automatically when dropped.
struct TempSession {
    root: PathBuf,
}

impl TempSession {
    fn create() -> io::Result<Self> {
        let folder_name = format!("sosei-temp-{}", process::id());
        let root = env::temp_dir().join(folder_name);

        if root.exists() {
            fs::remove_dir_all(&root)?;
        }
        fs::create_dir_all(&root)?;

        Ok(Self { root })
    }
}

impl Drop for TempSession {
    fn drop(&mut self) {
        println!("\nCleaning up temporary workspace: {}", self.root.display());
        if let Err(err) = fs::remove_dir_all(&self.root) {
            eprintln!("warning: failed to remove temp dir: {err}");
        } else {
            println!("Temporary workspace wiped. Zero trace left.");
        }
    }
}

pub fn run() -> io::Result<()> {
    let session = TempSession::create()?;
    let workspace = session.root.join("workspace");
    fs::create_dir_all(&workspace)?;

    // Isolate global git config inside the temp folder so host PC settings stay untouched
    let isolated_gitconfig = session.root.join(".gitconfig");
    fs::write(&isolated_gitconfig, "")?;

    // If sosei.toml is present (e.g., on your pendrive), clone your repos into the sandbox
    if Path::new("sosei.toml").exists() {
        let manifest = Manifest::load()?;
        sync::sync_into(&manifest, &workspace)?;
    }

    let shell = default_shell();
    println!(
        "\nEntering temporary Sosei session ({}). Type 'exit' when done.\n",
        workspace.display()
    );

    let _status = Command::new(&shell)
        .current_dir(&workspace)
        .env("SOSEI_TEMP", "1")
        .env("GIT_CONFIG_GLOBAL", &isolated_gitconfig)
        .status()?;

    // When `run()` ends here, `session` goes out of scope and `Drop::drop` wipes the folder.
    Ok(())
}

fn default_shell() -> String {
    if cfg!(windows) {
        env::var("COMSPEC").unwrap_or_else(|_| String::from("cmd.exe"))
    } else {
        env::var("SHELL").unwrap_or_else(|_| String::from("/bin/sh"))
    }
}
