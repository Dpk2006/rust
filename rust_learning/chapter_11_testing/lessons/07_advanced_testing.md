# Lesson 7: Advanced Testing Concepts

## 🧪 Unit vs Integration
- **Unit Tests:** Inside the file (`mod tests`). Can test private functions.
- **Integration Tests:** In `tests/` directory. Can only test `pub` API. Treats your crate as an external library.

## 🏗️ Setup and Teardown
Rust doesn't have `beforeAll` / `afterAll` like JUnit.
**Pattern:** use `std::sync::Once` or a test helper function.

```rust
fn common_setup() -> Connection {
    // connect to db
}

#[test]
fn test_something() {
    let conn = common_setup(); // explicit setup
    // ...
}
```

## 🕵️ Mocking implies Generics
Rust doesn't have easy reflection/mocking.
To mock a database for testing, use **Traits**.

```rust
trait Database {
    fn get_user(&self, id: i32) -> User;
}

struct RealDB;
struct MockDB;

impl Database for RealDB { ... }
impl Database for MockDB {
    fn get_user(&self, _: i32) -> User { User::dummy() }
}

fn process_user<D: Database>(db: &D) { ... }
```
In tests, pass `MockDB`. In prod, pass `RealDB`.
This is **Dependency Injection**.
