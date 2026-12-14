//! Lesson 3.1: Structs, Tuple Structs, and `impl` Methods
//!
//! Key takeaways:
//! 1. **Named structs** group related fields with clear labels.
//! 2. **Tuple structs** (e.g., `struct UserId(u64)`) create distinct types for zero runtime cost (Newtype pattern).
//! 3. **`impl` blocks** attach behavior to structs:
//!    - Associated functions (no `self`, e.g. `User::new(...)`) act like constructors.
//!    - `&self` borrows immutably, `&mut self` mutates in place, `self` consumes the struct.
//! 4. **Struct update syntax** (`..existing`) reuses remaining fields from another instance.

#[derive(Debug, Clone, PartialEq)]
pub struct User {
    pub username: String,
    pub email: String,
    pub active: bool,
    pub login_count: u64,
}

impl User {
    /// Associated function (constructor) using field init shorthand.
    pub fn new(username: impl Into<String>, email: impl Into<String>) -> Self {
        Self {
            username: username.into(),
            email: email.into(),
            active: true,
            login_count: 0,
        }
    }

    /// Immutable method (`&self`): reads without modifying or consuming.
    pub fn summary(&self) -> String {
        format!(
            "{} <{}> (active: {}, logins: {})",
            self.username, self.email, self.active, self.login_count
        )
    }

    /// Mutable method (`&mut self`): updates state in place.
    pub fn record_login(&mut self) {
        self.login_count += 1;
    }

    /// Consuming method (`self`): transforms the struct into something else and drops `self`.
    pub fn into_username(self) -> String {
        self.username
    }
}

/// Tuple struct (Newtype pattern): prevents accidentally mixing up `Meters` and `Seconds`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meters(pub f64);

pub fn run() {
    println!("--- 3.1 Structs & Methods ---");

    let mut user = User::new("waleed", "waleed@example.com");
    user.record_login();
    user.record_login();
    println!("User: {}", user.summary());

    // Struct update syntax: copies `active` & `login_count` from `user` (since they are `Copy`),
    // while giving new `String` values so `user` is not moved.
    let backup = User {
        username: String::from("waleed_backup"),
        email: String::from("backup@example.com"),
        ..user
    };
    println!("Backup: {}", backup.summary());

    // Consuming method moves `backup`:
    let name = backup.into_username();
    println!("Consumed backup username: {name}");

    let distance = Meters(42.5);
    println!("Distance tuple struct: {distance:?} ({} m)", distance.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_user_logins() {
        let mut u = User::new("alice", "alice@example.com");
        assert_eq!(u.login_count, 0);
        u.record_login();
        assert_eq!(u.login_count, 1);
        assert_eq!(u.into_username(), "alice");
    }
}
