# Sosei (創世) 🌌

### Your Universe of Development

> Every project deserves its own world, and Sosei is where those worlds begin.

**Sosei** is a Rust-based CLI tool for managing your development workspace.

The idea is simple: instead of manually cloning repositories, organising folders, and setting up the same workspace every time you move to another machine, define your repositories in one manifest and let Sosei handle the workspace.

It can create and manage a repository list, sync projects into a workspace, and launch temporary development sessions that clean themselves up when you're done.

**Create your own world. Carry it anywhere.**

---

## 🌱 The Idea

Every developer has their own little universe of projects.

Some are active, some are abandoned, some are experiments, and some are things you swear you'll finish someday.

But managing all of them across different machines can get messy.

Sosei aims to make that process easier through a portable, manifest-driven workspace.

Your `sosei.toml` describes your workspace and the repositories inside it. Sosei reads that configuration and handles the repetitive Git operations.

The goal is to make recreating your development environment less of a chore.

## ✨ Features

### Workspace Manifest

- Initialise a workspace configuration using `sosei init`.
- Define a workspace directory.
- Keep a list of repositories in `sosei.toml`.
- Optionally define a default GitHub username.

### Repository Management

- List repositories registered in your manifest.
- Add repositories using different input formats.
- Remove repositories from the manifest.
- Prevent duplicate repository names (case-insensitive).

Supported `add` formats:

```bash
sosei add https://github.com/user/repo.git
sosei add user/repo
sosei add repo
```

The last format uses the `github_user` configured in `sosei.toml`.

### Workspace Sync

Run:

```bash
sosei sync
```

Sosei checks the repositories in your manifest:

- Clones repositories that aren't present in the workspace.
- Pulls existing Git repositories to update them.
- Reports failed clone or pull operations without immediately stopping the entire sync.

### Temporary Sessions

Run:

```bash
sosei temp
```

Sosei creates a temporary workspace inside the operating system's temporary directory.

- If a `sosei.toml` exists in the current directory, its repositories are cloned into the temporary workspace.
- Starts your default shell inside that workspace.
- Uses a separate temporary Git global configuration file.
- Cleans up the temporary directory when the session ends.

Type `exit` to leave the session.

**Note:** This is a temporary filesystem workspace, not a container or a security sandbox. It does not isolate the operating system or guarantee that every application leaves no traces outside the temporary directory.

---

## 🛠️ Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Core application |
| Git | Repository cloning and updating |
| TOML-style manifest | Workspace configuration |
| CLI | User interaction |
| Standard library | Filesystem, environment and process management |

No heavy framework is needed. Sosei is built around Rust's standard library and external Git commands.

## 🚀 Getting Started

### Prerequisites

- Rust and Cargo
- Git installed and available in your PATH
- A shell supported by your operating system
- GitHub access for the repositories you want to clone

### Installation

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

## 📖 Commands

| Command | Description |
|---|---|
| `sosei init` | Create a starter `sosei.toml` manifest |
| `sosei list` | Display repositories registered in the manifest |
| `sosei add <repo>` | Add a repository |
| `sosei remove <repo>` | Remove a repository from the manifest |
| `sosei sync` | Clone or pull repositories into the workspace |
| `sosei temp` | Start a temporary development session |
| `sosei help` | Display available commands |

### Example Workflow

```bash
# Create the manifest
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

## ⚙️ Configuration

Sosei uses a `sosei.toml` file in the current working directory.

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

### Configuration fields

| Field | Description |
|---|---|
| `workspace_dir` | Location where repositories are synced |
| `github_user` | Default GitHub username for shorthand repository names |
| `repos` | Array of repositories managed by Sosei |
| `name` | Repository name and local directory name |
| `url` | Git remote URL |

The `workspace_dir` supports `~/` expansion during sync, using the home directory environment variable available on the system.

**A note about temporary sessions:** `sosei temp` uses its own temporary directory rather than the configured `workspace_dir`. It uses the manifest's repository list when a manifest is present in the current directory.

## 📂 Project Structure

```text
Sosei/
├── src/
│   ├── main.rs       # Application entry point
│   ├── cli.rs        # Command handling and help
│   ├── manifest.rs   # Manifest loading, saving and repo management
│   ├── sync.rs       # Repository clone and pull operations
│   └── temp.rs       # Temporary workspace and shell session
├── sosei.toml        # Workspace manifest (generated by init)
├── Cargo.toml
└── README.md
```

## 🧭 Philosophy

Sosei comes from the idea of creation — 創世.

Every project deserves its own world, and every developer should have a space where those worlds can exist without unnecessary friction.

Whether it's a serious project, a random experiment, or another repository that might sit untouched for six months, Sosei is meant to make managing that universe a little easier.

## 🚧 Development Status

The core CLI workflow is implemented:

- [x] CLI command dispatch
- [x] Manifest initialisation
- [x] Manifest loading and saving
- [x] Repository listing
- [x] Repository addition and removal
- [x] Git clone and pull synchronisation
- [x] Temporary workspace creation
- [x] Temporary session cleanup
- [x] Isolated Git global configuration for temporary sessions

Further improvements and testing are still part of the journey.

---

Built with Rust, curiosity, and probably too many unfinished projects.
