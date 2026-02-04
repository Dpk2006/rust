# Lesson 3: Cargo Workspaces

## 🎯 What is a Workspace?
A set of packages that share the same `Cargo.lock` and output directory.

## 📂 Structure
```
my_workspace/
├── Cargo.toml          # Workspace manifest
├── adder/
│   ├── Cargo.toml
│   └── src/
│       └── main.rs
└── add_one/
    ├── Cargo.toml
    └── src/
        └── lib.rs
```

## 🔧 Workspace Cargo.toml
```toml
[workspace]
members = [
    "adder",
    "add_one",
]
```

## 🎯 Benefits
1. **Shared dependencies**: One `Cargo.lock` for all
2. **Unified builds**: `cargo build` builds everything
3. **Easy cross-package testing**: `cargo test` tests all

## 💻 Usage
```bash
cd my_workspace
cargo build              # Builds all packages
cargo test               # Tests all packages
cargo run -p adder       # Run specific binary
```

## 🔗 Using Workspace Crates
In `adder/Cargo.toml`:
```toml
[dependencies]
add_one = { path = "../add_one" }
```

This is exactly how we structured the DSA module!
