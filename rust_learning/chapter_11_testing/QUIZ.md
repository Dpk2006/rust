# Chapter 11 Quiz: Writing Automated Tests

---

## Section 1: Basics (Questions 1-5)

### Question 1
What attribute marks a function as a test?
- A) `#[test]`
- B) `#[unit_test]`
- C) `@Test`
- D) `test!`

### Question 2
How do you run tests?
- A) `cargo test`
- B) `rust test`
- C) `./test`
- D) `cargo run --tests`

### Question 3
What macro checks a boolean condition?
- A) `assert!()`
- B) `check!()`
- C) `verify!()`
- D) `test!()`

### Question 4
What macro checks equality?
- A) `assert_eq!()`
- B) `equals!()`
- C) `same!()`
- D) `check_equal!()`

### Question 5
What configuration attribute prevents test code from being compiled in release?
- A) `#[cfg(test)]`
- B) `#[test_only]`
- C) `#[debug]`
- D) `#[not_release]`

---

## Section 2: Advanced Testing (Questions 6-10)

### Question 6
How to test that code panic?
- A) `#[should_panic]`
- B) `#[expect_panic]`
- C) `#[will_panic]`
- D) `assert_panic!()`

### Question 7
How to check panic message contains specific text?
- A) `#[should_panic(expected = "text")]`
- B) `#[should_panic("text")]`
- C) `assert_panic_message!()`
- D) Cannot check message

### Question 8
Can tests return Result<(), E>?
- A) Yes
- B) No
- C) Only integration tests
- D) Only with special attribute

### Question 9
Can you use #[should_panic] with Result return?
- A) No
- B) Yes
- C) Sometimes
- D) Only in integration tests

### Question 10
What's the benefit of Result in tests?
- A) Can use ? operator
- B) Faster execution
- C) Better error messages
- D) Required for I/O

---

## Section 3: Organization (Questions 11-15)

### Question 11
Where do unit tests go?
- A) Same file as code, in tests module
- B) tests/ directory
- C) src/tests/
- D) Separate file

### Question 12
Where do integration tests go?
- A) tests/ directory
- B) src/tests/
- C) Same file as code
- D) integration/ directory

### Question 13
Can unit tests access private functions?
- A) Yes
- B) No
- C) Only with special attribute
- D) Only in same module

### Question 14
Can integration tests access private functions?
- A) No, only public API
- B) Yes, all functions
- C) With special import
- D) Depends

### Question 15
How to share code between integration tests?
- A) tests/common/mod.rs
- B) tests/common.rs
- C) tests/helpers.rs
- D) Cannot share

---

<details>
<summary><b>Answers</b></summary>

1. **A** - `#[test]`
2. **A** - `cargo test`
3. **A** - `assert!()`
4. **A** - `assert_eq!()`
5. **A** - `#[cfg(test)]`
6. **A** - `#[should_panic]`
7. **A** - `#[should_panic(expected = "text")]`
8. **A** - Yes
9. **A** - No
10. **A** - Can use ? operator
11. **A** - Same file as code, in tests module
12. **A** - tests/ directory
13. **A** - Yes
14. **A** - No, only public API
15. **A** - tests/common/mod.rs

**Scoring:**
- 13-15: Master Tester! 🏆
- 10-12: Great! ⭐
- 7-9: Review needed 📚
- Below 7: Reread chapter 🔄

</details>
