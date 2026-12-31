use std::fs;
use std::io;
use std::path::Path;

const DEFAULT_MANIFEST: &str = r#"# Sosei Workspace Manifest
workspace_dir = "~/SoseiWorkspace"

[[repos]]
name = "Sosei"
url = "https://github.com/Vicky404-git/Sosei.git"

[[repos]]
name = "NNN"
url = "https://github.com/Vicky404-git/NNN.git"
"#;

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
