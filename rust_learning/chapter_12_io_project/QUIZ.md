# Chapter 12 Quiz: I/O Project (minigrep)

---

## Section 1: Command Line & Files (Questions 1-5)

### Question 1
How do you get command line arguments?
- A) `std::env::args()`
- B) `std::args()`
- C) `argv`
- D) `get_args()`

### Question 2
What type does `env::args()` return?
- A) Iterator
- B) Vec<String>
- C) Array
- D) String

### Question 3
How to read a file to a String?
- A) `fs::read_to_string(path)`
- B) `File::read(path)`
- C) `read_file(path)`
- D) `String::from_file(path)`

### Question 4
What's the first argument in args?
- A) The binary name
- B) First user argument
- C) Empty string
- D) Program path

### Question 5
What does `collect()` need?
- A) Type annotation
- B) Nothing
- C) Size parameter
- D) Iterator only

---

## Section 2: Organization (Questions 6-10)

### Question 6
Where should logic go in a binary project?
- A) lib.rs
- B) main.rs
- C) Either is fine
- D) Doesn't matter

### Question 7
What should main.rs do?
- A) Parse args, call lib, handle errors
- B) Contain all logic
- C) Only print output
- D) Just call lib

### Question 8
What's a Config struct for?
- A) Group related configuration
- B) Store global state
- C) Replace main function
- D) Handle errors

### Question 9
What should `run` function return?
- A) `Result<(), Box<dyn Error>>`
- B) `()`
- C) `String`
- D) `bool`

### Question 10
How to handle errors from run?
- A) `if let Err(e)` and exit
- B) `unwrap()`
- C) `panic!()`
- D) Ignore them

---

## Section 3: TDD & Features (Questions 11-15)

### Question 11
What's the TDD cycle?
- A) Red, Green, Refactor
- B) Write, Test, Debug
- C) Code, Build, Run
- D) Think, Code, Test

### Question 12
How to check environment variables?
- A) `env::var("NAME")`
- B) `getenv("NAME")`
- C) `ENV["NAME"]`
- D) `env!("NAME")`

### Question 13
What does `is_err()` return?
- A) `true` if Err
- B) `false` if Err
- C) The error
- D) Option<Error>

### Question 14
How to print to stderr?
- A) `eprintln!()`
- B) `println!()`
- C) `print_err!()`
- D) `eprint!()`

### Question 15
Why separate stdout and stderr?
- A) Allows redirecting output separately
- B) Required by Rust
- C) Faster performance
- D) No reason

---

<details>
<summary><b>Answers</b></summary>

1. **A** - `std::env::args()`
2. **A** - Iterator
3. **A** - `fs::read_to_string(path)`
4. **A** - The binary name
5. **A** - Type annotation
6. **A** - lib.rs
7. **A** - Parse args, call lib, handle errors
8. **A** - Group related configuration
9. **A** - `Result<(), Box<dyn Error>>`
10. **A** - `if let Err(e)` and exit
11. **A** - Red, Green, Refactor
12. **A** - `env::var("NAME")`
13. **A** - `true` if Err
14. **A** - `eprintln!()`
15. **A** - Allows redirecting output separately

**Scoring:**
- 13-15: Project Master! 🏆
- 10-12: Excellent! ⭐
- 7-9: Review needed 📚
- Below 7: Revisit lessons 🔄

</details>
