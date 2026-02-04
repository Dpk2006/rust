# Chapter 7 Quiz: Packages, Crates, and Modules

---

## Section 1: Basics (Questions 1-5)

### Question 1
What is a crate?
- A) A binary or library
- B) A module
- C) A package
- D) A function

### Question 2
What command creates a new binary crate?
- A) `cargo new myproject`
- B) `cargo init myproject`
- C) `rustc myproject`
- D) `cargo build myproject`

### Question 3
What is the crate root for a library?
- A) `src/lib.rs`
- B) `src/main.rs`
- C) `Cargo.toml`
- D) `mod.rs`

### Question 4
Are items in a module private or public by default?
- A) Private
- B) Public
- C) Depends on location
- D) Neither

### Question 5
How do you make a function public?
- A) `pub fn my_function()`
- B) `public fn my_function()`
- C) `export fn my_function()`
- D) `fn pub my_function()`

---

## Section 2: Paths (Questions 6-10)

### Question 6
What does `crate::` mean in a path?
- A) Start from crate root
- B) Current module
- C) Parent module
- D) External crate

### Question 7
What does `super::` refer to?
- A) Parent module
- B) Crate root
- C) Current module
- D) Superuser access

### Question 8
Can a child module access private items in parent?
- A) Yes
- B) No

### Question 9
Can a parent module access private items in child?
- A) No (unless pub)
- B) Yes
- C) Sometimes
- D) Depends

### Question 10
What's an absolute path?
- A) Starts with `crate::`
- B) Starts with module name
- C) Starts with `super::`
- D) Any path

---

## Section 3: `use` Keyword (Questions 11-15)

### Question 11
What does `use` do?
- A) Brings paths into scope
- B) Creates modules
- C) Exports items
- D) Imports files

### Question 12
Idiomatic: How to bring functions into scope?
- A) Bring parent module
- B) Bring function directly
- C) Either is fine
- D) Never use `use` for functions

### Question 13
How do you rename an import?
- A) `use std::io::Result as IoResult;`
- B) `use std::io::Result rename IoResult;`
- C) `use std::io::Result -> IoResult;`
- D) Cannot rename

### Question 14
What is `pub use`?
- A) Re-exports for external use
- B) Public import
- C) Protected import
- D) Same as `use`

### Question 15
Idiomatic: How to use HashMap?
- A) `use std::collections::HashMap;`
- B) `use std::collections;` then `collections::HashMap`
- C) Either is fine
- D) Don't use `use`

---

<details>
<summary><b>Answers</b></summary>

1. **A** - A binary or library
2. **A** - `cargo new myproject`
3. **A** - `src/lib.rs`
4. **A** - Private
5. **A** - `pub fn my_function()`
6. **A** - Start from crate root
7. **A** - Parent module
8. **A** - Yes
9. **A** - No (unless pub)
10. **A** - Starts with `crate::`
11. **A** - Brings paths into scope
12. **A** - Bring parent module
13. **A** - `use std::io::Result as IoResult;`
14. **A** - Re-exports for external use
15. **A** - `use std::collections::HashMap;`

**Scoring:**
- 13-15: Excellent! 🏆
- 10-12: Good! ⭐
- 7-9: Review needed 📚
- Below 7: Reread chapter 🔄

</details>
