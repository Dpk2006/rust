// Advanced Structs Exercises

#[derive(Debug)]
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
}

// Tuple Struct (Newtype Pattern)
struct Color(i32, i32, i32);

// Unit Struct
struct AlwaysEqual;

impl User {
    fn build(email: String, username: String) -> User {
        User {
            email,
            username,
            sign_in_count: 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_struct_update_syntax() {
        let u1 = User::build("email1".to_string(), "user1".to_string());
        
        // TODO: Create u2 using update syntax from u1, but with new email
        // let u2 = ...
        
        // assert_eq!(u2.username, "user1");
        // assert_eq!(u2.email, "new_email");
    }

    #[test]
    fn test_tuple_structs() {
        let black = Color(0, 0, 0);
        // TODO: assert that black.0 is 0
    }
    
    // Advanced: Ownership
    #[test]
    fn test_struct_ownership() {
        let u1 = User::build("a".into(), "b".into());
        let u2 = u1; // Move
        // println!("{}", u1.email); // Uncommenting this should cause compile error
        // Prove u2 is valid
        assert_eq!(u2.email, "a");
    }
}
