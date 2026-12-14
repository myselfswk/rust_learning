//! Lesson 8.3: Declarative Macros (`macro_rules!`)
//!
//! Key takeaways:
//! 1. **Declarative macros** (`macro_rules!`) match against Rust syntax trees at compile
//!    time and expand into valid Rust code (just like `vec![]` or `println!()`).
//! 2. Metavariables use fragment specifiers such as `$x:expr` (expression), `$k:ident`,
//!    or `$t:ty` (type).
//! 3. Repetitions `$( ... ),*` (zero or more) and `$( ... ),+` (one or more) let you build
//!    variadic APIs (since Rust functions cannot have variadic arguments).
//! 4. Macros are **hygienic**: local variables inside a macro won't accidentally collide
//!    with variables in the caller's scope.

/// Creates a `std::collections::HashMap<String, V>` from `key => value` pairs.
#[macro_export]
macro_rules! string_map {
    () => {
        ::std::collections::HashMap::new()
    };
    ($($key:expr => $value:expr),+ $(,)?) => {{
        let mut map = ::std::collections::HashMap::new();
        $(
            map.insert(::std::string::String::from($key), $value);
        )+
        map
    }};
}

/// Computes the maximum of 1 or more expressions at compile-time-expanded call sites.
#[macro_export]
macro_rules! max_of {
    ($single:expr) => {
        $single
    };
    ($first:expr, $($rest:expr),+ $(,)?) => {{
        let tail_max = $crate::max_of!($($rest),+);
        if $first > tail_max { $first } else { tail_max }
    }};
}

pub fn run() {
    println!("\n--- 8.3 Declarative Macros (macro_rules!) ---");

    let scores = string_map! {
        "alice" => 95,
        "bob" => 88,
        "charlie" => 91,
    };
    println!("string_map! -> {scores:?}");

    let highest = max_of!(12, 47, 9, 31);
    println!("max_of!(12, 47, 9, 31) = {highest}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn builds_hashmap_with_string_map_macro() {
        let empty: std::collections::HashMap<String, i32> = string_map!();
        assert!(empty.is_empty());

        let ports = string_map! {
            "http" => 80,
            "https" => 443,
        };
        assert_eq!(ports.get("http"), Some(&80));
        assert_eq!(ports.get("https"), Some(&443));
    }

    #[test]
    fn finds_max_with_variadic_macro() {
        assert_eq!(max_of!(5), 5);
        assert_eq!(max_of!(3, 19, 7, 12), 19);
    }
}
