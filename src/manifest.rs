use std::fs;
use std::io;
use std::path::PathBuf;
use std::env;

const DEFAULT_MANIFEST: &str = r#"# Sosei Workspace Manifest
workspace_dir = "~/SoseiWorkspace"
github_user = "Vicky404-git"

[[repos]]
name = "Sosei"
url = "https://github.com/Vicky404-git/sosei.git"

[[repos]]
name = "NNN"
url = "https://github.com/Vicky404-git/NNN.git"
"#;

pub fn manifest_path() -> PathBuf {
    let local = PathBuf::from("sosei.toml");
    if local.exists() {
        return local;
    }

    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let beside_exe = dir.join("sosei.toml");
            if beside_exe.exists() {
                return beside_exe;
            }
        }
    }

    if let Ok(home) = env::var("HOME").or_else(|_| env::var("USERPROFILE")) {
        return PathBuf::from(home)
            .join(".config")
            .join("sosei")
            .join("sosei.toml");
    }

    local
}

pub struct Repo {
    pub name: String,
    pub url: String,
}

pub struct Manifest {
    pub workspace_dir: String,
    pub github_user: Option<String>,
    pub repos: Vec<Repo>,
}

impl Manifest {
    pub fn load() -> io::Result<Self> {
        let path = manifest_path();
        if !path.exists() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "sosei.toml not found — run `sosei init` first",
            ));
        }

        let content = fs::read_to_string(path)?;
        let mut workspace_dir = String::from("~/SoseiWorkspace");
        let mut github_user: Option<String> = None;
        let mut repos = Vec::new();
        let mut current_name: Option<String> = None;
        let mut current_url: Option<String> = None;

        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            if line == "[[repos]]" {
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
                    "github_user" if !val.is_empty() => github_user = Some(val.to_string()),
                    "name" => current_name = Some(val.to_string()),
                    "url" => current_url = Some(val.to_string()),
                    _ => {}
                }
            }
        }

        if let (Some(name), Some(url)) = (current_name.take(), current_url.take()) {
            repos.push(Repo { name, url });
        }

        Ok(Self {
            workspace_dir,
            github_user,
            repos,
        })
    }

    pub fn save(&self) -> io::Result<()> {
        let mut out = format!(
            "# Sosei Workspace Manifest\nworkspace_dir = \"{}\"\n",
            self.workspace_dir
        );

        if let Some(user) = &self.github_user {
            out.push_str(&format!("github_user = \"{user}\"\n"));
        }

        for repo in &self.repos {
            out.push_str(&format!(
                "\n[[repos]]\nname = \"{}\"\nurl = \"{}\"\n",
                repo.name, repo.url
            ));
        }

        let path = manifest_path();
        if let Some(parent) = path.parent(){
            if !parent.as_os_str().is_empty(){
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(path, out)
    }
}

pub fn init() -> io::Result<()> {
    let path = manifest_path();

    if path.exists() {
        println!("Manifest already exists at {}", path.display());
        return Ok(());
    }

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    fs::write(&path, DEFAULT_MANIFEST)?;
    println!("Created {} — edit it to list your GitHub repos.", path.display());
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

pub fn add(target: Option<&str>) -> io::Result<()> {
    let raw = target.map(str::trim).filter(|s| !s.is_empty()).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: sosei add <repo | username/repo | url>",
        )
    })?;

    let mut manifest = Manifest::load()?;
    let (name, url) = resolve_repo(raw, manifest.github_user.as_deref())?;

    // Case-insensitive check prevents folder collisions on macOS/Windows filesystems
    if manifest
        .repos
        .iter()
        .any(|r| r.name.eq_ignore_ascii_case(&name))
    {
        println!("Repository '{name}' is already in sosei.toml.");
        return Ok(());
    }

    println!("Added {name} ({url})");
    manifest.repos.push(Repo { name, url });
    manifest.save()
}

fn resolve_repo(raw: &str, default_user: Option<&str>) -> io::Result<(String, String)> {
    // Case 1: Full URL (https://... or git@...)
    if raw.starts_with("http://") || raw.starts_with("https://") || raw.starts_with("git@") {
        let last = raw.rsplit(['/', ':']).next().unwrap_or(raw);
        let name = last.trim_end_matches(".git").to_string();
        return Ok((name, raw.to_string()));
    }

    // Case 2: username/repo (or username/repo.git)
    if let Some((owner, repo_part)) = raw.split_once('/') {
        let name = repo_part.trim_end_matches(".git");
        if owner.is_empty() || name.is_empty() || name.contains('/') {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("invalid repo shorthand: '{raw}'"),
            ));
        }
        let url = format!("https://github.com/{owner}/{name}.git");
        return Ok((name.to_string(), url));
    }

    // Case 3: Just repo or repo.git -> uses github_user from sosei.toml
    let user = default_user.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "github_user is not set in sosei.toml — pass <username>/<repo> or add github_user = \"your-username\"",
        )
    })?;

    let name = raw.trim_end_matches(".git");
    let url = format!("https://github.com/{user}/{name}.git");
    Ok((name.to_string(), url))
}

pub fn remove(target: Option<&str>) -> io::Result<()> {
    let name = target
        .map(str::trim)
        .map(|s| s.trim_end_matches(".git"))
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "usage: sosei remove <repo>")
        })?;

    let mut manifest = Manifest::load()?;
    let before = manifest.repos.len();
    manifest
        .repos
        .retain(|r| !r.name.eq_ignore_ascii_case(name));

    if manifest.repos.len() == before {
        println!("Repository '{name}' not found in sosei.toml.");
        return Ok(());
    }

    println!("Removed '{name}' from sosei.toml.");
    manifest.save()
}










#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_shorthand_with_default_user() {
        let (name, url) = resolve_repo("SOZO.git", Some("Vicky404-git")).unwrap();
        assert_eq!(name, "SOZO");
        assert_eq!(url, "https://github.com/Vicky404-git/SOZO.git");

        let (name2, url2) = resolve_repo("Clanka", Some("Vicky404-git")).unwrap();
        assert_eq!(name2, "Clanka");
        assert_eq!(url2, "https://github.com/Vicky404-git/Clanka.git");
    }

    #[test]
    fn resolves_owner_repo_and_full_url() {
        let (name, url) = resolve_repo("rust-lang/rustlings", None).unwrap();
        assert_eq!(name, "rustlings");
        assert_eq!(url, "https://github.com/rust-lang/rustlings.git");

        let (name2, url2) = resolve_repo("https://github.com/torvalds/linux.git", None).unwrap();
        assert_eq!(name2, "linux");
        assert_eq!(url2, "https://github.com/torvalds/linux.git");
    }

    #[test]
    fn errors_when_github_user_missing_for_bare_repo() {
        assert!(resolve_repo("SOZO", None).is_err());
    }
}
