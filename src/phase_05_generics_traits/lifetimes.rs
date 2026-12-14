//! Lesson 5.4: Explicit Lifetime Annotations (`'a`)
//!
//! Key takeaways:
//! 1. **Lifetimes** ensure every reference remains valid for as long as it is used—never dangling.
//! 2. Lifetime annotations (`'a`) do **not** change how long values live; they describe the
//!    *relationship* between input and output reference lifetimes to the borrow checker.
//! 3. **Lifetime Elision**: Rust infers lifetimes in common cases (e.g., `fn first_word(s: &str) -> &str`),
//!    so explicit `'a` is only required when ambiguity exists (e.g., two `&str` inputs returning `&str`).
//! 4. Structs holding references (`struct Excerpt<'a>`) must declare `'a` so the struct cannot
//!    outlive the borrowed data.
//! 5. `'static` means a reference can live for the entire program (e.g., string literals).

/// Returns the longer of two string slices.
/// `'a` tells the compiler the returned slice is valid for at least the overlap
/// (shorter) of `x` and `y`'s lifetimes.
pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

/// A struct that borrows a slice instead of owning a `String`.
#[derive(Debug, PartialEq, Eq)]
pub struct Excerpt<'a> {
    pub part: &'a str,
}

impl<'a> Excerpt<'a> {
    /// Elision rule 3 applies here: `&self` gives its lifetime to the returned `&str`.
    pub fn content(&self) -> &str {
        self.part
    }

    /// Combines `'a` with a second independent lifetime or `announcement`.
    pub fn announce_and_return(&self, announcement: &str) -> &'a str {
        println!("Attention: {announcement}");
        self.part
    }
}

/// `'static` string literal lives for the entire binary duration.
pub fn app_banner() -> &'static str {
    "Rust Learning v0.1"
}

pub fn run() {
    println!("\n--- 5.4 Explicit Lifetimes ('a) ---");

    let s1 = String::from("long string is long");
    {
        let s2 = String::from("xyz");
        let result = longest(s1.as_str(), s2.as_str());
        println!("The longest string is: '{result}'");
    } // `s2` and `result` end here; `s1` is still valid.

    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap_or(&novel);
    let excerpt = Excerpt {
        part: first_sentence,
    };
    println!("Excerpt content: '{}'", excerpt.content());
    let returned = excerpt.announce_and_return("New chapter");
    println!("Returned excerpt: '{returned}' | Banner: {}", app_banner());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_longest_slice_across_scopes() {
        let outer = String::from("abcd");
        let inner = String::from("xyz");
        assert_eq!(longest(&outer, &inner), "abcd");
        assert_eq!(longest("hi", "hello"), "hello");
    }

    #[test]
    fn borrows_excerpt_with_lifetime() {
        let text = String::from("First sentence. Second sentence.");
        let first = text.split('.').next().expect("non-empty");
        let excerpt = Excerpt { part: first };
        assert_eq!(excerpt.content(), "First sentence");
        assert_eq!(excerpt.announce_and_return("Test"), "First sentence");
    }
}
