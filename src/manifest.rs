use std::fs;
use std::io;
use std::path::Path;

const DEFAULT_MANIFEST: &str = r#"# Sosei Workspace Manifest
workspace_dir = "~/SoseiWorkspace"

[[repos]]
name = "Sosei"
url = "https://github.com/Vicky404-git/sosei.git"

[[repos]]
name = "NNN"
url = "https://github.com/Vicky404-git/NNN.git"
"#;

pub struct Repo {
    pub name: String,
    pub url: String,
}

pub struct Manifest {
    pub workspace_dir: String,
    pub repos: Vec<Repo>,
}

impl Manifest {
    pub fn load() -> io::Result<Self> {
        let path = Path::new("sosei.toml");
        if !path.exists() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "sosei.toml not found — run `sosei init` first",
            ));
        }

        let content = fs::read_to_string(path)?;
        let mut workspace_dir = String::from("~/SoseiWorkspace");
        let mut repos = Vec::new();
        let mut current_name: Option<String> = None;
        let mut current_url: Option<String> = None;

        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            if line == "[[repos]]" {
                // `.take()` pulls the String out of `Some(...)` and resets it to `None`
                if let (Some(name), Some(url)) = (current_name.take(), current_url.take()) {
                    repos.push(Repo { name, url });
                }
                continue;
            }

            if let Some((key, val)) = line.split_once('=') {
                let key = key.trim();
                let val = val.trim().trim_matches('"');

                match key {
                    "workspace_dir" => workspace_dir = val.to_string(),
                    "name" => current_name = Some(val.to_string()),
                    "url" => current_url = Some(val.to_string()),
                    _ => {}
                }
            }
        }

        // Flush the final `[[repos]]` block at the bottom of the file
        if let (Some(name), Some(url)) = (current_name.take(), current_url.take()) {
            repos.push(Repo { name, url });
        }

        Ok(Self {
            workspace_dir,
            repos,
        })
    }
}

pub fn init() -> io::Result<()> {
    let manifest_path = Path::new("sosei.toml");

    if manifest_path.exists() {
        println!("sosei.toml already exists in this directory.");
        return Ok(());
    }

    fs::write(manifest_path, DEFAULT_MANIFEST)?;
    println!("Created sosei.toml — edit it to list your GitHub repos.");
    Ok(())
}

pub fn list() -> io::Result<()> {
    let manifest = Manifest::load()?;

    println!("Workspace: {}", manifest.workspace_dir);
    println!("Repositories ({}):", manifest.repos.len());

    if manifest.repos.is_empty() {
        println!("  (none — use `sosei add` or edit sosei.toml)");
        return Ok(());
    }

    for repo in &manifest.repos {
        println!("  - {:<16} {}", repo.name, repo.url);
    }

    Ok(())
}
