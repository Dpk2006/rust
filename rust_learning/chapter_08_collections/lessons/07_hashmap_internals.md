# Lesson 7: Hashing Under the Hood

## 🗺️ How HashMap Works
It uses a hashing function to map keys to indices in an array ("buckets").

## 🛡️ SipHash (Security)
By default, Rust uses **SipHash**.
- **Pros:** Resistant to "HashDoS" attacks (where attackers flood your map with colliding keys to slow it down to O(n)).
- **Cons:** Slightly slower than non-cryptographic hashes.

**Performance Tip:** If you trust your input (e.g., in a game loop) and need raw speed, you can swap the hasher (e.g., `fxhash` crate).

## 💥 Handling Collisions
When two keys hash to the same bucket:
- Rust uses **Robbin Hood Hashing** (a variant of open addressing).
- It doesn't use Linked Lists (chaining) like Java. This is more cache-efficient.

## 💾 Ownership
- `insert(k, v)` takes ownership of keys and values.
- `get(&k)` takes a reference.
- Keys must implement `Eq` and `Hash`. F32/F64 **do not** implement `Hash` (because of NaN). You can't use floats as map keys!
