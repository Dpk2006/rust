# Chapter 9 Quiz: Error Handling

---

## Section 1: Basics (Questions 1-5)

### Question 1
What macro causes the program to crash?
- A) `panic!()`
- B) `crash!()`
- C) `error!()`
- D) `abort!()`

### Question 2
What enum is used for recoverable errors?
- A) `Result<T, E>`
- B) `Option<T>`
- C) `Error<T>`
- D) `Recoverable<T>`

### Question 3
What are the variants of `Result<T, E>`?
- A) `Ok(T)` and `Err(E)`
- B) `Some(T)` and `None`
- C) `Success(T)` and `Failure(E)`
- D) `Good(T)` and `Bad(E)`

### Question 4
What does `unwrap()` do?
- A) Returns value or panics
- B) Always returns value
- C) Converts to Option
- D) Ignores errors

### Question 5
What's better than `unwrap()` for debugging?
- A) `expect("message")`
- B) `debug()`
- C) `assert()`
- D) Still `unwrap()`

---

## Section 2: Error Propagation (Questions 6-10)

### Question 6
What does the `?` operator do?
- A) Returns `Err` early or unwraps `Ok`
- B) Converts error to string
- C) Panics on error
- D) Ignores error

### Question 7
Can you use `?` in a function that returns `()`?
- A) No, must return `Result` or `Option`
- B) Yes, always
- C) Only in main
- D) Only with Option

### Question 8
What does `?` call on errors?
- A) `From::from` for conversion
- B) `panic!`
- C) `unwrap()`
- D) Nothing

### Question 9
How to make main return Result?
- A) `fn main() -> Result<(), Box<dyn Error>>`
- B) `fn main() -> Result<()>`
- C) `fn main() -> Error`
- D) Cannot

### Question 10
What's equivalent to return early pattern?
- A) `?` operator
- B) `unwrap()`
- C) `expect()`
-D) `match`

---

## Section 3: Guidelines (Questions 11-15)

### Question 11
When should you panic?
- A) Impossible states, examples, tests
- B) File not found
- C) Network errors
- D) Always

### Question 12
When should you use Result?
- A) Expected failures, production code
- B) Examples only
- C) Tests only
- D) Never

### Question 13
How to create custom error types?
- A) Implement `Error` trait
- B) Use panic!
- C) Use String
- D) Cannot

### Question 14
What trait enables `?` conversion?
- A) `From`
- B) `Into`
- C) `Try`
- D) `Convert`

### Question 15
Best practice for validation?
- A) Encode in types (e.g., Guess struct)
- B) Check everywhere
- C) Always panic
- D) Ignore invalid data

---

<details>
<summary><b>Answers</b></summary>

1. **A** - `panic!()`
2. **A** - `Result<T, E>`
3. **A** - `Ok(T)` and `Err(E)`
4. **A** - Returns value or panics
5. **A** - `expect("message")`
6. **A** - Returns `Err` early or unwraps `Ok`
7. **A** - No, must return `Result` or `Option`
8. **A** - `From::from` for conversion
9. **A** - `fn main() -> Result<(), Box<dyn Error>>`
10. **A** - `?` operator
11. **A** - Impossible states, examples, tests
12. **A** - Expected failures, production code
13. **A** - Implement `Error` trait
14. **A** - `From`
15. **A** - Encode in types

**Scoring:**
- 13-15: Expert! 🏆
- 10-12: Great! ⭐
- 7-9: Review needed 📚
- Below 7: Reread chapter 🔄

</details>
