# Chapter 3 Quiz: Common Programming Concepts

---

## Section 1: Variables (Questions 1-5)

### Question 1
Variables in Rust are immutable by default.
- A) True
- B) False

### Question 2
What keyword makes a variable mutable?
- A) `var`
- B) `mut`
- C) `mutable`
- D) `let mut`

### Question 3
What is shadowing?
- A) Making variables private
- B) Declaring a new variable with the same name
- C) Copying a variable
- D) Deleting a variable

### Question 4
Can you change a variable's type when shadowing?
- A) Yes
- B) No

###Question 5
What's the difference between `const` and `let`?
- A) No difference
- B) const requires type annotation
- C) const can be global
- D) Both B and C

---

## Section 2: Functions (Questions 6-10)

### Question 6
Are function parameter types required?
- A) Yes, always
- B) No, Rust infers them
- C) Only for public functions

### Question 7
What does this return?
```rust
fn five() -> i32 {
    5
}
```
- A) Nothing
- B) 5
- C) Error
- D) ()

### Question 8
What's the difference between statements and expressions?
- A) Statements return values
- B) Expressions return values
- C) No difference

### Question 9
Does `return` keyword require semicolon?
- A) Yes
- B) No
- C) Optional

### Question 10
Can functions return multiple values?
- A) Yes, using tuples
- B) No
- C) Only with special syntax

---

<details>
<summary><b>Answers</b></summary>

1. **A** - True
2. **D** - `let mut`
3. **B** - Declaring a new variable with the same name
4. **A** - Yes
5. **D** - Both B and C
6. **A** - Yes, always
7. **B** - 5
8. **B** - Expressions return values
9. **C** - Optional (but required if followed by more code)
10. **A** - Yes, using tuples

</details>
