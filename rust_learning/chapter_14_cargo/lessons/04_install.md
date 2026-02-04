# Lesson 4: Installing Binaries and Extending Cargo

## 🎯 Installing Binaries
Install command-line tools from crates.io:

```bash
cargo install ripgrep   # Fast search tool
cargo install bat       # Better 'cat' with syntax highlighting
cargo install exa       # Modern 'ls' replacement
```

Installed binaries go to `~/.cargo/bin` (make sure it's in your PATH).

## 🔧 Custom Cargo Commands
Any binary named `cargo-something` becomes a cargo subcommand!

**Example:** If you `cargo install cargo-watch`:
```bash
cargo watch -x run  # Auto-rebuild on file changes
```

## 📦 Useful Tools to Install
- `cargo-edit`: Add/remove dependencies from command line
- `cargo-outdated`: Check for outdated dependencies
- `cargo-tree`: View dependency tree
- `cargo-audit`: Security vulnerability scan

```bash
cargo install cargo-edit
cargo add serde  # Adds serde to Cargo.toml!
```
