//! Lesson 3.3: `Option<T>` and `Result<T, E>` (No `null` in Rust!)
//!
//! Key takeaways:
//! 1. Rust has **no `null`**. Absence of a value is represented explicitly by `Option<T>`:
//!    `Some(T)` or `None`.
//! 2. Recoverable failure is represented by `Result<T, E>`: `Ok(T)` or `Err(E)`.
//! 3. Combinators like `map`, `and_then`, `unwrap_or`, and `let ... else` let you
//!    handle optional/fallible values cleanly without nested `match` pyramids.

pub fn run() {
    println!("\n--- 3.3 Option<T> & Result<T, E> ---");

    // 1. `Option<T>`: safe lookup with fallback
    let users = ["alice", "bob", "charlie"];
    let found = find_user_index(&users, "bob");
    let missing = find_user_index(&users, "dave");
    println!("Index of 'bob': {found:?}, 'dave': {missing:?}");
    println!("With default: {}", missing.unwrap_or(0));

    // 2. Transforming `Option<T>` with `.map()` without unwrapping
    let first_len = users.first().copied().map(str::len);
    println!("Mapped Option length of first user: {first_len:?}");

    // 3. `let ... else` (Rust 1.65+): clean early exit when a pattern doesn't match
    println!("Greet Some: {}", greet_optional(Some("Waleed")));
    println!("Greet None: {}", greet_optional(None));

    // 4. `Result<T, E>`: parsing & fallible operations
    match parse_port("8080") {
        Ok(port) => println!("Parsed valid port: {port}"),
        Err(err) => println!("Port error: {err}"),
    }
    println!("Invalid port result: {:?}", parse_port("0"));
    println!("Non-numeric port result: {:?}", parse_port("abc"));
}

/// Searches a slice and returns `Option<usize>` instead of `-1` or `null`.
pub fn find_user_index(users: &[&str], target: &str) -> Option<usize> {
    users.iter().position(|&u| u == target)
}

/// Demonstrates `let ... else` for flat, readable early returns.
pub fn greet_optional(name: Option<&str>) -> String {
    let Some(n) = name else {
        return String::from("Hello, Guest!");
    };
    format!("Hello, {n}!")
}

/// Parses a TCP port string, rejecting `0` as an invalid port.
pub fn parse_port(raw: &str) -> Result<u16, String> {
    let port: u16 = raw
        .parse()
        .map_err(|_| format!("'{raw}' is not a valid u16"))?;

    if port == 0 {
        return Err(String::from("port 0 is reserved"));
    }
    Ok(port)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_or_returns_none() {
        let list = ["a", "b"];
        assert_eq!(find_user_index(&list, "b"), Some(1));
        assert_eq!(find_user_index(&list, "z"), None);
    }

    #[test]
    fn greets_with_let_else() {
        assert_eq!(greet_optional(Some("Ada")), "Hello, Ada!");
        assert_eq!(greet_optional(None), "Hello, Guest!");
    }

    #[test]
    fn parses_valid_and_invalid_ports() {
        assert_eq!(parse_port("443"), Ok(443));
        assert!(parse_port("0").is_err());
        assert!(parse_port("not_a_number").is_err());
    }
}
