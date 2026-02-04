# Chapter 14 Quiz: Cargo and Crates.io

---

## Questions 1-15

### Question 1
What profile does `cargo build` use?
- A) dev
- B) release  
- C) debug
- D) test

### Question 2
What profile does `cargo build --release` use?
- A) release
- B) prod
- C) optimized
- D) deploy

### Question 3
Where do you configure release profiles?
- A) Cargo.toml
- B) cargo.config
- C) build.rs
- D) release.toml

### Question 4
What opt-level means no optimization?
- A) 0
- B) 1
- C) none
- D) false

### Question 5
What generates documentation?
- A) `cargo doc`
- B) `cargo docs`
- C) `rustdoc`
- D) `cargo help`

### Question 6
What comment syntax creates documentation?
- A) `///`
- B) `//!`
- C) `//**`
- D) `#`

### Question 7
How to publish to crates.io?
- A) `cargo publish`
- B) `cargo deploy`
- C) `cargo upload`
- D) `cargo push`

### Question 8
What versioning scheme does Rust use?
- A) SemVer
- B) CalVer
- C) Sequential
- D) Custom

### Question 9
What defines a workspace?
- A) `[workspace]` in Cargo.toml
- B) workspace.toml
- C) Multiple Cargo.toml files
- D) cargo.workspace

### Question 10
Where are installed binaries placed?
- A) `~/.cargo/bin`
- B) `/usr/local/bin`
- C) `./target/bin`
- D) `~/bin`

### Question 11
How to install a binary crate?
- A) `cargo install name`
- B) `cargo add name`
- C) `cargo get name`
- D) `cargo download name`

### Question 12
What makes a custom cargo command?
- A) Binary named `cargo-something`
- B) Plugin in `.cargo/`
- C) Extension in Cargo.toml
- D) Special attribute

### Question 13
What removes a version from crates.io?
- A) `cargo yank`
- B) `cargo remove`
- C) `cargo delete`
- D) Cannot remove

### Question 14
Do workspaces share Cargo.lock?
- A) Yes
- B) No
- C) Optional
- D) Depends

### Question 15
What's LTO?
- A) Link-time optimization
- B) Load-time optimization
- C) Library type option
- D) License type option

---

<details>
<summary><b>Answers</b></summary>

1. **A** - dev
2. **A** - release
3. **A** - Cargo.toml
4. **A** - 0
5. **A** - `cargo doc`
6. **A** - `///`
7. **A** - `cargo publish`
8. **A** - SemVer
9. **A** - `[workspace]` in Cargo.toml
10. **A** - `~/.cargo/bin`
11. **A** - `cargo install name`
12. **A** - Binary named `cargo-something`
13. **A** - `cargo yank`
14. **A** - Yes
15. **A** - Link-time optimization

**Scoring:**
- 13-15: Cargo Expert! 🏆
- 10-12: Great! ⭐
- 7-9: Review needed 📚
- Below 7: Reread chapter 🔄

</details>
