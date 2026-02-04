# Lesson 4: Cargo - Rust's Build Tool

## 🎯 Objective
Master Cargo, Rust's package manager and build system.

## 📦 What is Cargo?

Cargo is your all-in-one tool for Rust development:
- ✅ Package manager (like npm, pip, maven)
- ✅ Build system
- ✅ Test runner
- ✅ Documentation generator
- ✅ Dependency manager

## 🔧 Essential Commands

### Creating Projects
```bash
cargo new my_project        # Create new project
cargo init                  # Initialize in current directory
```

### Building & Running
```bash
cargo build                 # Compile (debug mode)
cargo run                   # Compile + run
cargo build --release       # Optimized build
```

**Debug vs Release:**
- Debug: Fast compilation, slower execution, includes debug symbols
- Release: Slow compilation, fast execution, optimized

### Development Workflow
```bash
cargo check                 # Check if code compiles (FAST!)
cargo fmt                   # Auto-format code
cargo clippy                # Run linter for suggestions
```

**Pro Tip:** Use `cargo check` constantly while coding - it's much faster than `cargo build`!

### Testing & Documentation
```bash
cargo test                  # Run all tests
cargo doc                   # Generate documentation
cargo doc --open            # Generate + open in browser
```

### Running Examples
```bash
cargo run --example hello   # Run examples/hello.rs
```

## 📁 Project Structure

```
my_project/
├── Cargo.toml              # Configuration & dependencies
├── Cargo.lock              # Exact dependency versions (auto-generated)
├── src/
│   ├── main.rs            # Binary entry point
│   └── lib.rs             # Library entry point
├── examples/              # Example programs
├── tests/                 # Integration tests
└── target/                # Build output (don't commit!)
    ├── debug/             # Debug builds
    └── release/           # Release builds
```

## ⚙️ Cargo.toml

The configuration file:

```toml
[package]
name = "my_project"
version = "0.1.0"
edition = "2021"

[dependencies]
# Add external crates here
# serde = "1.0"
```

**Sections:**
- `[package]` - Project metadata
- `[dependencies]` - External libraries (crates)
- `[dev-dependencies]` - Dependencies only for tests
- `[build-dependencies]` - Dependencies for build scripts

## 📚 Adding Dependencies

From [crates.io](https://crates.io):

```toml
[dependencies]
rand = "0.8"
serde = { version = "1.0", features = ["derive"] }
```

Then run:
```bash
cargo build  # Downloads and compiles dependencies
```

## 🚀 Development Workflow

**Recommended workflow:**

1. **While coding:**
   ```bash
   cargo check  # Quick syntax check
   ```

2. **Before committing:**
   ```bash
   cargo fmt     # Format code
   cargo clippy  # Check for improvements
   cargo test    # Run tests
   ```

3. **For production:**
   ```bash
   cargo build --release
   ```

## ✅ Try It Yourself

Run the example:
```bash
cargo run --example 04_cargo_demo
```

## 🧪 Experiments

1. Run `cargo check` and note how fast it is
2. Try `cargo build` and see the `target/` directory
3. Run `cargo clippy` to see helpful suggestions
4. Try `cargo tree` to see dependency tree

## 💡 Key Takeaways

- Always use Cargo (not `rustc` directly) for projects
- `cargo check` for quick feedback while coding
- `cargo build --release` for production
- `Cargo.toml` manages dependencies
- `cargo fmt` and `cargo clippy` keep code clean

## 🎓 Cargo Cheat Sheet

| Command | Purpose |
|---------|---------|
| `cargo new` | Create project |
| `cargo build` | Compile |
| `cargo run` | Compile + run |
| `cargo check` | Quick check |
| `cargo test` | Run tests |
| `cargo doc` | Generate docs |
| `cargo fmt` | Format code |
| `cargo clippy` | Lint code |
| `cargo clean` | Delete build artifacts |
| `cargo update` | Update dependencies |

---

**Congratulations!** You've completed Chapter 1! 🎉

**Next:** Move to Chapter 2 to build a guessing game!
