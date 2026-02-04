# Lesson 1: Packages and Crates

## 📦 What is a Crate?
A **crate** is a binary or library.
- **Binary crate:** Has a `main` function. Can be run.
- **Library crate:** No `main`. Defines functionality for others.

## 📂 Packages
A **package** is one or more crates that provide a set of functionality.
It is defined by a `Cargo.toml`.

```toml
[package]
name = "my_project"
version = "0.1.0"
```

## 🎯 DSA Context
When you built `dsa_rust`, you created a **Workspace** containing multiple **Packages**.
- `dsa_rust/arrays_vectors` is a package.
- `dsa_rust/sorting` is a package.

This structure allows you to keep your algorithms organized and compiled separately!
