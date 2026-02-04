# Lesson 1: Customizing Builds with Release Profiles

## 🎯 Two Main Profiles

### `dev` Profile (Default for `cargo build`)
Optimized for fast compilation and debugging.

### `release` Profile (For `cargo build --release`)
Optimized for runtime performance.

## ⚙️ Configuration in Cargo.toml
```toml
[profile.dev]
opt-level = 0  # No optimizations (fast compile)

[profile.release]
opt-level = 3  # Maximum optimizations (slow compile, fast runtime)
```

## 📊 Optimization Levels
- `0`: No optimization
- `1`: Basic optimization
- `2`: Some optimization
- `3`: Full optimization (default for release)

## 🎯 Common Customizations
```toml
[profile.release]
opt-level = 3
lto = true           # Link-time optimization (slower build, smaller binary)
codegen-units = 1    # Better optimization (slower build)

[profile.dev]
opt-level = 1        # Slightly optimize dev builds
```

## ⚖️ Trade-offs
- **dev**: Fast compilation, slow runtime, large binary
- **release**: Slow compilation, fast runtime, small binary

Always benchmark your release builds!
