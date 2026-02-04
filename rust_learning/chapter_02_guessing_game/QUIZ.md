# Chapter 2 Quiz: Programming a Guessing Game

Test your knowledge! Try without looking at materials first.

---

## Section 1: User Input (Questions 1-5)

### Question 1
Which module do you import for console input/output?
- A) `std::input`
- B) `std::io`
- C) `std::console`
- D) `std::stdin`

### Question 2
What does `.read_line()` return?
- A) `String`
- B) `Option<String>`
- C) `Result<usize, Error>`
- D) `bool`

### Question 3
Why must the variable be `mut` in `let mut guess = String::new()`?
- A) To allocate memory
- B) Because `.read_line()` modifies it
- C) For performance
- D) It doesn't need to be mut

### Question 4
What does `.trim()` do?
- A) Converts to lowercase
- B) Removes whitespace and newlines
- C) Converts to number
- D) Validates input

### Question 5
How do you convert a string to a number?
- A) `.to_number()`
- B) `.convert()`
- C) `.parse()`
- D) `.as_number()`

---

## Section 2: Random Numbers (Questions 6-10)

### Question 6
Which crate do you use for random numbers?
- A) `random`
- B) `rng`
- C) `rand`
- D) `std::random`

### Question 7
How do you add a dependency to your project?
- A) `cargo add rand`
- B) Edit `Cargo.toml` `[dependencies]`
- C) `rustc --add rand`
- D) Create `dependencies.txt`

### Question 8
What's the difference between `1..100` and `1..=100`?
- A) No difference
- B) First is 1-99, second is 1-100
- C) First is inclusive, second is exclusive
- D) Syntax error

### Question 9
What does `rand::thread_rng()` do?
- A) Creates a thread
- B) Returns a random generator
- C) Generates a number
- D) Sets random seed

### Question 10
How do you generate a random number 1-100?
- A) `rand::gen(1, 100)`
- B) `rand::random(1..100)`
- C) `rand::thread_rng().gen_range(1..=100)`
- D) `random::number(100)`

---

## Section 3: Comparing & Match (Questions 11-15)

### Question 11
What does `.cmp()` return?
- A) `bool`
- B) `i32`
- C) `Ordering`
- D) `Option<bool>`

### Question 12
What are the three `Ordering` variants?
- A) Less, More, Same
- B) Smaller, Bigger, Equal
- C) Less, Greater, Equal
- D) Low, High, Match

### Question 13
Is `match` exhaustive in Rust?
- A) Yes, must handle all cases
- B) No, default is optional
- C) Only for enums
- D) Only with `_`

### Question 14
What does `_` mean in match?
- A) Placeholder
- B) Catch-all pattern
- C) Error
- D) Continue

### Question 15
Can `match` return a value?
- A) Yes
- B) No
- C) Only with let
- D) Only numbers

---

## Section 4: Loops (Questions 16-20)

### Question 16
Which loop runs forever?
- A) `while true`
- B) `loop`
- C) `for`
- D) Both A and B

### Question 17
How do you exit a loop?
- A) `exit`
- B) `return`
- C) `break`
- D) `stop`

### Question 18
What does `continue` do?
- A) Exits loop
- B) Skips to next iteration
- C) Restarts program
- D) Does nothing

### Question 19
Can `loop` return a value?
- A) No
- B) Yes, with `break value`
- C) Only with return
- D) Only numbers

### Question 20
What's the correct for loop syntax for 1-10?
- A) `for i in 1..10`
- B) `for (i = 1; i <= 10; i++)`
- C) `for i in 1..=10`
- D) Both A and C

---

<details>
<summary><b>Click for Answers</b></summary>

## Answer Key

1. **B** - `std::io`
2. **C** - `Result<usize, Error>` (returns bytes read or error)
3. **B** - Because `.read_line()` modifies it
4. **B** - Removes whitespace and newlines
5. **C** - `.parse()`
6. **C** - `rand`
7. **B** - Edit `Cargo.toml` `[dependencies]`
8. **B** - First is 1-99, second is 1-100
9. **B** - Returns a random generator
10. **C** - `rand::thread_rng().gen_range(1..=100)`
11. **C** - `Ordering`
12. **C** - Less, Greater, Equal
13. **A** - Yes, must handle all cases
14. **B** - Catch-all pattern
15. **A** - Yes
16. **D** - Both A and B (but `loop` is preferred)
17. **C** - `break`
18. **B** - Skips to next iteration
19. **B** - Yes, with `break value`
20. **D** - Both A and C (C includes 10)

## Scoring
- 18-20: 🏆 Excellent!
- 15-17: ⭐ Great job!
- 12-14: ✅ Good!
- 9-11: 📚 Review needed
- Below 9: 🔄 Reread chapter

</details>

---

**Ready for more? Move to [Chapter 3: Common Programming Concepts](../chapter_03_common_concepts/)**
