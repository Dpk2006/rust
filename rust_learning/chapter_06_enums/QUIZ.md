# Chapter 6 Quiz: Enums and Pattern Matching

---

## Section 1: Enums (Questions 1-5)

### Question 1
What is an enum?
- A) A type with multiple variants
- B) A number type
- C) An array
- D) A string type

### Question 2
Can enum variants hold data?
- A) Yes
- B) No

### Question 3
How do you create an enum value?
- A) `EnumName::Variant`
- B) `Variant`
- C) `new Variant()`
- D) `EnumName.Variant`

### Question 4
Can different enum variants hold different types?
- A) Yes
- B) No

### Question 5
Can enums have methods?
- A) Yes, in impl block
- B) No

---

## Section 2: Option<T> (Questions 6-10)

### Question 6
What does Option<T> represent?
- A) A value that might be absent
- B) An error
- C) A configuration option
- D) A choice

### Question 7
What are Option's variants?
- A) Some(T) and None
- B) Value and Empty
- C) Ok and Err
- D) True and False

### Question 8
Why use Option instead of null?
- A) Compiler forces you to handle None case
- B) Faster
- C) Uses less memory
- D) Easier to write

### Question 9
What does `.unwrap()` do?
- A) Returns value or panics
- B) Always returns a value
- C) Returns None
- D) Checks if Some

### Question 10
What's safer than `.unwrap()`?
- A) `.unwrap_or(default)`
- B) `match`
- C) `.is_some()` check first
- D) All of the above

---

## Section 3: Match (Questions 11-15)

### Question 11
Is `match` exhaustive?
- A) Yes, must cover all cases
- B) No

### Question 12
What does `_` mean in match?
- A) Catch-all pattern
- B) Placeholder
- C) Wildcard
- D) All of the above

### Question 13
Can `match` return a value?
- A) Yes
- B) No

### Question 14
Can you use guards in match arms?
- A) Yes, with `if`
- B) No

### Question 15
What's `if let`?
- A) Shorthand for simple match
- B) Conditional assignment
- C) Error handling
- D) Loop variant

---

<details>
<summary><b>Answers</b></summary>

1. **A** - A type with multiple variants
2. **A** - Yes
3. **A** - `EnumName::Variant`
4. **A** - Yes
5. **A** - Yes, in impl block
6. **A** - A value that might be absent
7. **A** - Some(T) and None
8. **A** - Compiler forces you to handle None case
9. **A** - Returns value or panics
10. **D** - All of the above
11. **A** - Yes, must cover all cases
12. **D** - All of the above
13. **A** - Yes
14. **A** - Yes, with `if`
15. **A** - Shorthand for simple match

</details>
