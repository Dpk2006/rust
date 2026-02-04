# Chapter 15 Quiz: Smart Pointers

## Questions 1-20

### Question 1
What does Box<T> provide?
- A) Heap allocation
- B) Stack allocation
- C) Reference counting
- D) Thread safety

### Question 2
When do you need Box<T>?
- A) Recursive types
- B) Small types
- C) Always
- D) Never

### Question 3
What trait allows * operator?
- A) Deref
- B) Drop
- C) Clone
- D) Copy

### Question 4
What does Drop trait do?
- A) Cleanup when value goes out of scope
- B) Copy values
- C) Move values
- D) Clone values

### Question 5
What is Rc<T> for?
- A) Multiple ownership (single-threaded)
- B) Multiple ownership (multi-threaded)
- C) Mutable references
- D) Heap allocation

### Question 6
Rc<T> is immutable?
- A) Yes, only immutable access
- B) No, always mutable
- C) Depends
- D) Sometimes

### Question 7
What increments Rc count?
- A) Rc::clone()
- B) .clone()
- C) Both
- D) Neither

### Question 8
What is RefCell<T> for?
- A) Interior mutability
- B) Multiple ownership
- C) Thread safety
- D) Heap allocation

### Question 9
When are RefCell borrows checked?
- A) Runtime
- B) Compile time
- C) Never
- D) Both

### Question 10
What's the thread-safe version of Rc?
- A) Arc
- B) Mutex
- C) RwLock
- D) ThreadRc

### Question 11
Can Rc<RefCell<T>> be mutated?
- A) Yes
- B) No
- C) Only at compile time
- D) Only in unsafe

### Question 12
What prevents reference cycles?
- A) Weak<T>
- B) Arc<T>
- C) Box<T>
- D) RefCell<T>

### Question 13
Weak::upgrade returns?
- A) Option<Rc<T>>
- B) Rc<T>
- C) &T
- D) T

### Question 14
Does Weak increment strong count?
- A) No
- B) Yes
- C) Sometimes
- D) Depends

### Question 15
What's deref coercion?
- A) Automatic &T to &U conversion
- B) Manual conversion
- C) Type casting
- D) None

### Question 16
Box, Rc, RefCell are?
- A) Smart pointers
- B) Raw pointers
- C) References
- D) Values

### Question 17
RefCell panics when?
- A) Borrow rules violated at runtime
- B) Never
- C) At compile time
- D) Always

### Question 18
Can you implement Drop?
- A) Yes, for custom cleanup
- B) No, automatic only
- C) Only for primitives
- D) Only in unsafe

### Question 19
What's interior mutability?
- A) Mutate through immutable reference
- B) External mutation
- C) Thread-safe mutation
- D) Compile-time mutation

### Question 20
Best for graph data structure?
- A) Rc<RefCell<T>>
- B) Box<T>
- C) &T
- D) T

<details>
<summary><b>Answers</b></summary>

1. A, 2. A, 3. A,4. A, 5. A, 6. A, 7. A, 8. A, 9. A, 10. A,
11. A, 12. A, 13. A, 14. A, 15. A, 16. A, 17. A, 18. A, 19. A, 20. A

**Scoring:** 18-20: Expert 🏆 | 15-17: Great ⭐ | 12-14: Good 📚 | <12: Review 🔄
</details>
