# Chapter 10 Quiz: Generic Types, Traits, and Lifetimes

---

## Section 1: Generics (Questions 1-5)

### Question 1
What is a generic type parameter?
- A) A placeholder for any type
- B) A specific type
- C) An interface
- D) A lifetime

### Question 2
Do generics have runtime cost?
- A) No (monomorphization)
- B) Yes
- C) Only for large types
- D) Depends on usage

### Question 3
Can you have multiple generic parameters?
- A) Yes
- B) No
- C) Maximum 2
- D) Only in structs

### Question 4
What's `<T: PartialOrd>`?
- A) Trait bound
- B) Type constraint
- C) Requirement
- D) All of the above

### Question 5
Can generics work with primitives and custom types?
- A) Yes
- B) No
- C) Only primitives
- D) Only custom types

---

## Section 2: Traits (Questions 6-12)

### Question 6
What is a trait?
- A) Shared behavior definition
- B) Like an interface
- C) Set of methods
- D) All of the above

### Question 7
Can traits have default implementations?
- A) Yes
- B) No

### Question 8
How do you use a trait as a parameter?
- A) `fn foo(item: &impl Trait)`
- B) `fn foo<T: Trait>(item: &T)`
- C) Both A and B
- D) Neither

### Question 9
What's a trait bound?
- A) Restriction on generic type
- B) Trait method
- C) Trait implementation
- D) Trait inheritance

### Question 10
Can you return `impl Trait`?
- A) Yes
- B) No

### Question 11
What's a `where` clause for?
- A) Cleaner trait bounds
- B) Conditional compilation
- C) Pattern matching
- D) Lifetime specification

### Question 12
Common derive traits?
- A) Debug, Clone, PartialEq
- B) Display, Drop
- C) Both
- D) Neither

---

## Section 3: Lifetimes (Questions 13-20)

### Question 13
What is a lifetime?
- A) Scope where reference is valid
- B) Duration of variable
- C) Memory address
- D) Type parameter

### Question 14
Do all references have lifetimes?
- A) Yes
- B) No

### Question 15
What's lifetime elision?
- A) Compiler infers lifetimes
- B) Removing lifetimes
- C) Lifetime error
- D) Static lifetime

### Question 16
What does `'static` mean?
- A) Lives entire program
- B) Static variable
- C) Constant
- D) Global

### Question 17
Lifetime annotation syntax?
- A) `&'a T`
- B) `&T'a`
- C) `'a &T`
- D) `T&'a`

### Question 18
Must struct fields' lifetimes match?
- A) Yes, if holding references
- B) No
- C) Only sometimes
- D) Never

### Question 19
Can you have multiple lifetime parameters?
- A) Yes
- B) No

### Question 20
Do lifetimes change how long values live?
- A) No, only describe relationships
- B) Yes
- C) Sometimes
- D) Only in structs

---

<details>
<summary><b>Answers</b></summary>

1. **A** - A placeholder for any type
2. **A** - No (monomorphization)
3. **A** - Yes
4. **D** - All of the above
5. **A** - Yes
6. **D** - All of the above
7. **A** - Yes
8. **C** - Both A and B
9. **A** - Restriction on generic type
10. **A** - Yes
11. **A** - Cleaner trait bounds
12. **A** - Debug, Clone, PartialEq
13. **A** - Scope where reference is valid
14. **A** - Yes
15. **A** - Compiler infers lifetimes
16. **A** - Lives entire program
17. **A** - `&'a T`
18. **A** - Yes, if holding references
19. **A** - Yes
20. **A** - No, only describe relationships

</details>
