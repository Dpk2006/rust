# Lesson 4: Bringing Paths into Scope with `use`

## 🎯 The `use` Keyword
Instead of writing full paths, bring items into scope.

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();  // Shorter!
}
```

## 🌳 Idiomatic Paths
**For functions:** Bring parent module, not function itself.
```rust
use crate::front_of_house::hosting;
hosting::add_to_waitlist();  // ✅ Clear it's external
```

**For structs/enums:** Bring full path.
```rust
use std::collections::HashMap;
let map = HashMap::new();  // ✅ Clear and common
```

## 📛 `as` for Aliases
```rust
use std::fmt::Result;
use std::io::Result as IoResult;  // Rename to avoid conflict
```

## 🌍 Re-exporting with `pub use`
Make items available to external code.
```rust
pub use crate::front_of_house::hosting;
// Now external code can do: my_library::hosting::add_to_waitlist()
```
