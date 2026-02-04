# Chapter 15: Smart Pointers

## 🎯 What You'll Learn
- Using `Box<T>` for heap allocation
- `Rc<T>` for reference counting
- `RefCell<T>` for interior mutability
- Memory leaks and reference cycles
- `Weak<T>` to prevent cycles

## 📚 Lessons
1. **[Box<T> - Heap Allocation](./lessons/01_box.md)**
2. **[Deref Trait](./lessons/02_deref.md)**
3. **[Drop Trait](./lessons/03_drop.md)**
4. **[Rc<T> - Reference Counting](./lessons/04_rc.md)**
5. **[RefCell<T> - Interior Mutability](./lessons/05_refcell.md)**
6. **[Reference Cycles and Memory Leaks](./lessons/06_cycles.md)**

## 💡 Quick Reference
- `Box<T>`: Owned pointer to heap data
- `Rc<T>`: Multiple owners (single-threaded)
- `Arc<T>`: Multiple owners (thread-safe)
- `RefCell<T>`: Mutable borrows checked at runtime

**Next:** [Chapter 16: Fearless Concurrency](../chapter_16_concurrency/README.md)
