# Chapter 13 Quiz: Functional Programming

---

## Section 1: Closures (Questions 1-8)

### Question 1
What is a closure?
- A) Anonymous function capturing environment
- B) Named function
- C) Loop structure
- D) Module

### Question 2
Which captures by taking ownership?
- A) `move ||`
- B) `|| `
- C) `&mut ||`
- D) `ref ||`

### Question 3
What trait allows closure to be called once?
- A) `FnOnce`
- B) `Fn`
- C) `FnMut`
- D) `Once`

### Question  4
What trait allows closure to be called multiple times immutably?
- A) `Fn`
- B) `FnMut`
- C) `FnOnce`
- D) `Function`

### Question 5
Which trait allows mutable capture?
- A) `FnMut`
- B) `Fn`
- C) `FnOnce`
- D) `Mut`

### Question 6
Do closures require type annotations?
- A) No, types are inferred
- B) Yes, always
- C) Only for parameters
- D) Only for return

### Question 7
Can a closure's types change after first call?
- A) No, locked after first use
- B) Yes, always flexible
- C) Only with move
- D) Depends on trait

### Question 8
Why use `move` with threads?
- A) Thread may outlive scope
- B) Faster execution
- C) Required by Rust
- D) Better type inference

---

## Section 2: Iterators (Questions 9-16)

### Question 9
Are iterators lazy?
- A) Yes, until consumed
- B) No, eager evaluation
- C) Sometimes
- D) Depends on type

### Question 10
What method consumes iterator into Vec?
- A) `collect()`
- B) `into_vec()`
- C) `to_vec()`
- D) `vec()`

### Question 11
What does `map` do?
- A) Transforms each element
- B) Filters elements
- C) Sums elements
- D) Counts elements

### Question 12
What does `filter` do?
- A) Keeps elements matching predicate
- B) Transforms elements
- C) Takes first N
- D) Skips elements

### Question 13
Required method for Iterator trait?
- A) `next`
- B) `map`
- C) `filter`
- D) `collect`

### Question 14
What does `sum()` return for empty iterator?
- A) 0 (zero value)
- B) None
- C) Error
- D) 1

### Question 15
Can you chain multiple adaptors?
- A) Yes
- B) No
- C) Only 3 max
- D) Only map and filter

### Question 16
Iterator vs loop performance?
- A) Same (zero-cost)
- B) Loops faster
- C) Iterators slower
- D) Depends

---

## Section 3: Advanced (Questions 17-20)

### Question 17
What does `type Item` mean in Iterator?
- A) Associated type for yielded values
- B) Generic parameter
- C) Trait bound
- D) Return type

### Question 18
Can iterators be infinite?
- A) Yes (e.g., `std::iter::repeat`)
- B) No, must be finite
- C) Only with special crate
- D) Only in nightly Rust

### Question 19
What's `IntoIterator` for?
- A) Converting types to iterators
- B) Consuming iterators
- C) Creating iterators
- D) Cloning iterators

### Question 20
Best practice?
- A) Prefer iterators (readable, safe)
- B) Never use iterators
- C) Only use for simple cases
- D) Loops always better

---

<details>
<summary><b>Answers</b></summary>

1. **A** - Anonymous function capturing environment
2. **A** - `move ||`
3. **A** - `FnOnce`
4. **A** - `Fn`
5. **A** - `FnMut`
6. **A** - No, types are inferred
7. **A** - No, locked after first use
8. **A** - Thread may outlive scope
9. **A** - Yes, until consumed
10. **A** - `collect()`
11. **A** - Transforms each element
12. **A** - Keeps elements matching predicate
13. **A** - `next`
14. **A** - 0 (zero value)
15. **A** - Yes
16. **A** - Same (zero-cost)
17. **A** - Associated type for yielded values
18. **A** - Yes (e.g., `std::iter::repeat`)
19. **A** - Converting types to iterators
20. **A** - Prefer iterators (readable, safe)

**Scoring:**
- 18-20: Functional Master! 🏆
- 15-17: Excellent! ⭐
- 12-14: Good progress 📚
- Below 12: Review lessons 🔄

</details>
