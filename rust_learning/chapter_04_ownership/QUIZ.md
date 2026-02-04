# Chapter 4 Quiz: Ownership

---

## Section 1: Ownership Rules (Questions 1-10)

### Question 1
What are the three ownership rules?
- A) Each value has an owner, one owner at a time, dropped when out of scope
- B) All variables are copied, safety first, no memory leaks
- C) Share everything, copy everything, delete nothing

### Question 2
What happens when ownership is transferred?
- A) Both variables are valid
- B) Original variable becomes invalid
- C) Value is copied

### Question 3
Which types implement Copy trait?
- A) String
- B) i32
- C) Vec<T>
- D) Box<T>

### Question 4
What does `.clone()` do?
- A) Shallow copy
- B) Deep copy
- C) Move
- D) Reference

### Question 5
When is memory freed?
- A) Manually with free()
- B) By garbage collector
- C) When owner goes out of scope
- D) Never

---

## Section 2: References (Questions 6-15)

### Question 6
What is borrowing?
- A) Taking ownership
- B) Creating a reference without taking ownership
- C) Copying a value

### Question 7
Can you have multiple immutable references?
- A) Yes
- B) No

### Question 8
Can you have multiple mutable references?
- A) Yes
- B) No, only one at a time

### Question 9
Can you have immutable and mutable references together?
- A) Yes
- B) No

### Question 10
What does `&` mean?
- A) Address of
- B) Reference
- C) Pointer
- D) All of the above

---

<details>
<summary><b>Answers</b></summary>

1. **A**
2. **B** - Original becomes invalid
3. **B** - i32 (and other simple types)
4. **B** - Deep copy
5. **C** - When owner goes out of scope
6. **B** - Creating a reference without taking ownership
7. **A** - Yes
8. **B** - No, only one at a time
9. **B** - No
10. **D** - All of the above

</details>
