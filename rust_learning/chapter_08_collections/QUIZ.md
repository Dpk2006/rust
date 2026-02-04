# Chapter 8 Quiz: Common Collections

---

## Section 1: Vectors (Questions 1-5)

### Question 1
How do you create an empty vector?
- A) `Vec::new()`
- B) `vec![]`
- C) `Vector::new()`
- D) Both A and B

### Question 2
How do you add elements to a vector?
- A) `.push(element)`
- B) `.add(element)`
- C) `.insert(element)`
- D) `.append(element)`

### Question 3
What happens if you access an invalid index?
- A) Returns None
- B) Panics
- C) Returns 0
- D) Undefined behavior

### Question 4
What's safer than indexing?
- A) `.get(index)`
- B) `.at(index)`
- C) `.safe_get(index)`
- D) `.try_get(index)`

### Question 5
Can you iterate and modify a vector simultaneously?
- A) Yes, with `&mut`
- B) No, borrowing rules prevent it
- C) Yes, with unsafe
- D) Depends on the vector

---

## Section 2: Strings (Questions 6-10)

### Question 6
What's the difference between `String` and `&str`?
- A) String is owned, &str is borrowed
- B) No difference
- C) String is mutable, &str is not
- D) Both A and C

### Question 7
How do you concatenate strings?
- A) `+` operator
- B) `format!` macro
- C) `.push_str()` method
- D) All of the above

### Question 8
Can you index into a String?
- A) No, strings are UTF-8
- B) Yes, with []
- C) Only with .get()
- D) Yes, but unsafe

### Question 9
How do you iterate over characters?
- A) `.chars()`
- B) `.bytes()`
- C) `.iter()`
- D) Both A and B

### Question 10
What does `.push_str()` do?
- A) Appends a string slice
- B) Inserts at beginning
- C) Replaces string
- D) Pushes a character

---

## Section 3: HashMaps (Questions 11-15)

### Question 11
How do you create a HashMap?
- A) `HashMap::new()`
- B) `hashmap!{}`
- C) `Map::new()`
- D) `new HashMap()`

### Question 12
What does `.get()` return?
- A) `Option<&V>`
- B) `V`
- C) `&V`
- D) `Result<V, E>`

### Question 13
What does `.entry()` do?
- A) Gets Entry API for a key
- B) Inserts a value
- C) Removes a value
- D) Checks if key exists

### Question 14
Does HashMap take ownership?
- A) Yes, for owned values
- B) No, always borrows
- C) Only for String
- D) Never

### Question 15
What's `.or_insert()`?
- A) Insert if key doesn't exist
- B) Always insert
- C) Update if exists
- D) Remove if exists

---

<details>
<summary><b>Answers</b></summary>

1. **D** - Both A and B
2. **A** - `.push(element)`
3. **B** - Panics
4. **A** - `.get(index)` returns Option
5. **B** - No, borrowing rules prevent it
6. **D** - Both A and C
7. **D** - All of the above
8. **A** - No, strings are UTF-8
9. **D** - Both A and B (.chars() for chars, .bytes() for bytes)
10. **A** - Appends a string slice
11. **A** - `HashMap::new()`
12. **A** - `Option<&V>`
13. **A** - Gets Entry API for a key
14. **A** - Yes, for owned values
15. **A** - Insert if key doesn't exist

</details>
