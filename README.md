# **Sosei (創世) 🌌**

### **Your Universe of Development**

> Every project deserves its own world, and Sosei is where those worlds begin.

**Sosei** is a Rust-based CLI tool for managing your development workspace.

Instead of manually cloning repositories, organising folders, and setting up the same workspace every time you move to another machine, define your repositories in one manifest and let Sosei handle the repetitive work.

It can manage your repository list, sync projects into a workspace, and launch temporary development sessions that clean themselves up when you're done.

**Create your own world. Carry it anywhere.**

## **🌱 The Idea**

Every developer has their own little universe of projects.

Some are active, some are abandoned, some are experiments, and some are things you swear you'll finish someday.

But managing all of them across different machines can get messy.

Sosei makes that process easier through a portable, manifest-driven workspace.

Your `sosei.toml` describes your workspace and the repositories inside it. Sosei resolves the manifest automatically, reads the configuration, and handles the repetitive Git operations.

Whether you're working from your main machine, another computer, or a USB drive, the goal is the same: make your development environment easier to recreate.

## **✨ Features**

### **Workspace Manifest**

- Initialise a workspace configuration using `sosei init`.
- Define a workspace directory.
- Keep a list of repositories in `sosei.toml`.
- Optionally define a default GitHub username.
- Automatically locate the manifest across local, portable, and global locations.

### **Multi-Path Manifest Resolution**

Sosei doesn't require `sosei.toml` to be in the current working directory.

It searches for the manifest in the following priority order:

1. `./sosei.toml` — local project or directory override.
2. `<directory-of-sosei-binary>/sosei.toml` — portable USB drive mode.
3. `~/.config/sosei/sosei.toml` — global configuration.

All core commands use this resolution automatically.

**Portable mode:** Keep the Sosei binary and a `sosei.toml` beside each other on a USB drive. Run Sosei from another directory, and it can still find that manifest.

### **Repository Management**

- List repositories registered in your manifest.
- Add repositories using different input formats.
- Remove repositories from the manifest.
- Prevent duplicate repository names using case-insensitive comparison.

Supported `add` formats:

```bash
sosei add https://github.com/user/repo.git
sosei add user/repo
sosei add repo
```

The last format uses the `github_user` configured in `sosei.toml`.

### **Workspace Sync**

Run:

```bash
sosei sync
```

Sosei checks the repositories in your manifest:

- Clones repositories that aren't present in the workspace.
- Pulls existing Git repositories to update them.
- Reports failed clone or pull operations without immediately stopping the entire sync.

The `workspace_dir` setting supports `~/` expansion.

### **Temporary Sessions**

Run:

```bash
sosei temp
```

Sosei creates a temporary workspace inside the operating system's temporary directory.

- Uses the resolved manifest to find repositories to clone.
- Starts your default shell inside the temporary workspace.
- Sets a separate temporary `GIT_CONFIG_GLOBAL` so the host's global Git configuration remains untouched.
- Automatically cleans up the temporary directory when the session ends.

Type `exit` to leave the session.

The cleanup is implemented using Rust's RAII pattern: when the temporary session goes out of scope, its `Drop` implementation removes the temporary workspace.

**Note:** This is a temporary filesystem workspace, not a container or a security sandbox. It does not isolate the operating system or guarantee that every application leaves no traces outside the temporary directory.

## **🛠️ Tech Stack**

| Technology            | Purpose                                        |
| --------------------- | ---------------------------------------------- |
| Rust (2024 edition)   | Core application                               |
| Git                   | Repository cloning and updating                |
| TOML-style manifest   | Workspace configuration                        |
| CLI                   | User interaction                               |
| Rust standard library | Filesystem, environment and process management |
| GitHub Actions        | Cross-OS CI and automated releases             |

Sosei currently has zero external Rust dependencies. It uses Rust's standard library and invokes the external Git executable for repository operations.

## **🚀 Getting Started**

### **Prerequisites**

- Git installed and available in your PATH.
- A shell supported by your operating system.
- GitHub access for the repositories you want to clone.

Rust and Cargo are only required if you're installing through Cargo or building from source.

### **Installation**

#### **Linux / macOS**

Run the one-line installer:

```bash
curl -fsSL https://raw.githubusercontent.com/Vicky404-git/sosei/master/install.sh | sh
```

The installer:

- Installs the appropriate prebuilt binary (`sosei-linux-x86_64` or `sosei-macos-arm64`) into `~/.local/bin/sosei`.
- Runs `sosei init` to create the initial manifest.
- Automatically uses `gh release download` when GitHub CLI is authenticated, allowing release downloads from private forks or repositories where you have access.

Make sure `~/.local/bin` is in your PATH.

#### **Windows (PowerShell)**

Run:

```powershell
irm https://raw.githubusercontent.com/Vicky404-git/sosei/master/install.ps1 | iex
```

The installer:

- Installs `sosei-windows-x86_64.exe` into `%USERPROFILE%\.sosei\bin\sosei.exe`.
- Adds the installation directory to your User PATH.
- Runs `sosei init` to create the initial manifest.

#### **Via Cargo**

If you have Rust and Cargo installed:

```bash
cargo install --git https://github.com/Vicky404-git/sosei
```

#### **Build from Source**

Clone the repository:

```bash
git clone https://github.com/Vicky404-git/sosei.git
cd sosei
```

Build the project:

```bash
cargo build --release
```

Run Sosei:

```bash
cargo run -- help
```

Or use the compiled binary:

```bash
./target/release/sosei help
```

On Windows, the compiled executable is located at:

```powershell
.\target\release\sosei.exe
```

## **📖 Commands**

| Command               | Description                                     |
| --------------------- | ----------------------------------------------- |
| `sosei init`          | Create a starter `sosei.toml` manifest          |
| `sosei list`          | Display repositories registered in the manifest |
| `sosei add <repo>`    | Add a repository                                |
| `sosei remove <repo>` | Remove a repository from the manifest           |
| `sosei sync`          | Clone or pull repositories into the workspace   |
| `sosei temp`          | Start a temporary development session           |
| `sosei help`          | Display available commands                      |

### **Example Workflow**

```bash
# Initialise a manifest
sosei init

# Add repositories
sosei add Vicky404-git/NNN
sosei add Vicky404-git/Blogz

# Check registered repositories
sosei list

# Clone or update everything
sosei sync

# Start a temporary session
sosei temp
```

You can run these commands from different directories. Sosei automatically resolves the manifest using its configured lookup priority.

## **⚙️ Configuration**

Sosei uses a `sosei.toml` manifest.

It searches for the file in this order:

| Priority | Location                     | Purpose                             |
| -------- | ---------------------------- | ----------------------------------- |
| 1        | `./sosei.toml`               | Local project or directory override |
| 2        | Beside the Sosei executable  | Portable USB drive configuration    |
| 3        | `~/.config/sosei/sosei.toml` | Global configuration                |

The first matching manifest takes priority.

Running `sosei init` generates a starter manifest:

```toml
# Sosei Workspace Manifest
workspace_dir = "~/SoseiWorkspace"
github_user = "Vicky404-git"

[[repos]]
name = "Sosei"
url = "https://github.com/Vicky404-git/sosei.git"

[[repos]]
name = "NNN"
url = "https://github.com/Vicky404-git/NNN.git"
```

### **Configuration fields**

| Field           | Description                                            |
| --------------- | ------------------------------------------------------ |
| `workspace_dir` | Location where repositories are synced                 |
| `github_user`   | Default GitHub username for shorthand repository names |
| `repos`         | Array of repositories managed by Sosei                 |
| `name`          | Repository name and local directory name               |
| `url`           | Git remote URL                                         |

### **Portable Configuration**

For a portable setup, place these together:

```plaintext
USB Drive/
├── sosei
└── sosei.toml
```

On Windows, the executable will be named `sosei.exe`.

Sosei can locate the manifest beside its executable even when launched from another working directory.

### **Global Configuration**

For a machine-wide default, keep your manifest at:

```plaintext
~/.config/sosei/sosei.toml
```

This allows you to invoke Sosei from different directories without maintaining a separate manifest in each one.

**A note about temporary sessions:** `sosei temp` uses its own temporary directory rather than the configured `workspace_dir`. It uses the repository list from the automatically resolved manifest.

## **🧪 Testing & CI/CD**

Sosei includes automated tests and GitHub Actions workflows to check its behaviour across operating systems.

### **Running Tests**

Run the complete test suite:

```bash
cargo test
```

The test suite includes:

- Unit tests in `src/manifest.rs`.
- Unit tests in `src/sync.rs`.
- Offline end-to-end CLI integration tests in `tests/cli_tests.rs`.
- Local bare Git repositories for testing Git operations without depending on remote repositories or network access.

### **GitHub Actions**

Two workflows handle automated builds, tests, and releases.

`ci.yml`**&#x20;— Continuous Integration**

- Runs on pushes and pull requests.
- Builds the project using Cargo.
- Runs the automated test suite.
- Tests across Ubuntu, macOS, and Windows.

`release.yml`**&#x20;— Automated Releases**

- Triggered by version tags matching `v*`.
- Builds native binaries for supported platforms.
- Attaches the generated binaries to the corresponding GitHub Release.

Release binaries:

| Platform       | Artifact                   |
| -------------- | -------------------------- |
| Linux x86_64   | `sosei-linux-x86_64`       |
| macOS ARM64    | `sosei-macos-arm64`        |
| Windows x86_64 | `sosei-windows-x86_64.exe` |

This keeps the release process consistent without requiring users to compile Sosei themselves.

## **📂 Project Structure**

```plaintext
Sosei/
├── .github/
│   └── workflows/
│       ├── ci.yml          # Cross-OS build and test matrix
│       └── release.yml     # Automated multi-OS GitHub Release builds
├── src/
│   ├── main.rs             # Application entry point
│   ├── cli.rs              # Subcommand dispatch and help output
│   ├── manifest.rs         # Multi-path lookup, parser/writer, init/list/add/remove
│   ├── sync.rs             # Git clone/pull synchronization and ~/ expansion
│   └── temp.rs             # RAII temporary workspace and isolated Git config
├── tests/
│   └── cli_tests.rs        # End-to-end CLI integration tests
├── install.sh              # Linux/macOS installer
├── install.ps1             # Windows PowerShell installer
├── Cargo.toml              # Zero external dependencies, Rust 2024 edition
├── Cargo.lock
└── README.md
```

## **🧭 Philosophy**

Sosei comes from the idea of creation — 創世.

Every project deserves its own world, and every developer should have a space where those worlds can exist without unnecessary friction.

Whether it's a serious project, a random experiment, or another repository that might sit untouched for six months, Sosei is meant to make managing that universe a little easier.

The point isn't to build another complicated development platform. It's to remove some of the repetitive work between having an idea and actually working on it.

## **🚧 Development Status**

The core CLI workflow and cross-platform distribution setup are implemented.

- CLI command dispatch and help output
- Manifest initialisation
- Manifest loading and saving
- Multi-path manifest resolution
- Local manifest override
- Portable executable-directory manifest lookup
- Global configuration lookup
- Repository listing
- Repository addition and removal
- Git clone and pull synchronisation
- Workspace path expansion
- Temporary workspace creation
- Temporary session cleanup using RAII
- Isolated Git global configuration for temporary sessions
- Linux/macOS installer
- Windows PowerShell installer
- GitHub Actions cross-OS CI workflow
- Automated multi-platform release workflow
- Manifest and sync unit tests
- Offline CLI integration tests using local bare Git repositories

Built with Rust, curiosity, and probably too many unfinished projects.
