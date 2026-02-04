# Chapter 5 Quiz: Using Structs

---

## Section 1: Struct Basics (Questions 1-5)

### Question 1
How do you define a struct?
- A) `struct Name { fields }`
- B) `class Name { fields }`
- C) `type Name = { fields }`
- D) `struct Name(fields)`

### Question 2
Are struct fields private or public by default?
- A) Public
- B) Private
- C) Depends on module

### Question 3
Can you make individual fields mutable?
- A) Yes
- B) No, entire struct must be mut

### Question 4
What is struct update syntax?
- A) `..other_struct`
- B) `...other_struct`
- C) `other_struct...`
- D) `extend(other_struct)`

### Question 5
What are tuple structs?
- A) Structs without field names
- B) Structs that hold tuples
- C) Invalid syntax
- D) Special structs

---

## Section 2: Methods (Questions 6-10)

### Question 6
Where do you define methods?
- A) Inside struct definition
- B) In `impl` block
- C) Separately
- D) Any of above

### Question 7
What is `&self`?
- A) Reference to the struct instance
- B) Mutable reference
- C) Ownership transfer
- D) Copy of struct

### Question 8
Can a struct have multiple `impl` blocks?
- A) Yes
- B) No

### Question 9
What's the difference between `self`, `&self`, and `&mut self`?
- A) No difference
- B) Ownership, immutable borrow, mutable borrow
- C) Public, private, protected
- D) Stack, heap, static

### Question 10
How do you call a method?
- A) `instance.method()`
- B) `method(instance)`
- C) `instance->method()`
- D) Both A and B

---

## Section 3: Associated Functions (Questions 11-15)

### Question 11
What are associated functions?
- A) Functions in impl block without `self`
- B) Helper functions
- C) Static methods
- D) All of the above

### Question 12
How do you call associated functions?
- A) `StructName::function()`
- B) `instance.function()`
- C) `function(StructName)`
- D) Both A and B

### Question 13
What's a common use for associated functions?
- A) Constructors
- B) Getters
- C) Setters
- D) All of the above

### Question 14
Can associated functions access instance data?
- A) Yes
- B) No, they don't have `self`

### Question 15
What's the convention for constructor names?
- A) `new`
- B) `create`
- C) `init`
- D) `constructor`

---

<details>
<summary><b>Answers</b></summary>

1. **A** - `struct Name { fields }`
2. **B** - Private (need `pub` for public)
3. **B** - No, entire struct must be mut
4. **A** - `..other_struct`
5. **A** - Structs without field names
6. **B** - In `impl` block
7. **A** - Reference to the struct instance
8. **A** - Yes
9. **B** - Ownership, immutable borrow, mutable borrow
10. **A** - `instance.method()`
11. **D** - All of the above
12. **A** - `StructName::function()`
13. **A** - Constructors (most common)
14. **B** - No, they don't have `self`
15. **A** - `new`

**Scoring:**
- 13-15: Excellent! 🏆
- 10-12: Good! ⭐
- 7-9: Review needed 📚
- Below 7: Reread chapter 🔄

</details>
