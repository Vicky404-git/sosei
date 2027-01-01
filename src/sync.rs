use crate::manifest::Manifest;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn run() -> io::Result<()> {
    let manifest = Manifest::load()?;
    let workspace = expand_tilde(&manifest.workspace_dir);
    sync_into(&manifest, &workspace)
}

pub fn sync_into(manifest: &Manifest, workspace: &Path) -> io::Result<()> {
    fs::create_dir_all(workspace)?;
    println!(
        "Syncing {} repos into {}...\n",
        manifest.repos.len(),
        workspace.display()
    );

    for repo in &manifest.repos {
        let target = workspace.join(&repo.name);

        if target.join(".git").exists() {
            println!("[pull]  {}", repo.name);
            let status = Command::new("git")
                .arg("-C")
                .arg(&target)
                .arg("pull")
                .status()?;

            if !status.success() {
                eprintln!("  warning: failed to pull {}", repo.name);
            }
        } else {
            println!("[clone] {} -> {}", repo.name, target.display());
            let status = Command::new("git")
                .arg("clone")
                .arg(&repo.url)
                .arg(&target)
                .status()?;

            if !status.success() {
                eprintln!("  warning: failed to clone {}", repo.name);
            }
        }
    }

    println!("\nSync complete.");
    Ok(())
}

fn expand_tilde(raw: &str) -> PathBuf {
    if let Some(rest) = raw.strip_prefix("~/") {
        if let Ok(home) = env::var("HOME").or_else(|_| env::var("USERPROFILE")) {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(raw)
}





#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_non_tilde_paths_unchanged() {
        assert_eq!(expand_tilde("/tmp/demo"), PathBuf::from("/tmp/demo"));
    }
}
