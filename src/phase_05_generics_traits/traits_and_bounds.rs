//! Lesson 5.2: Traits, Trait Bounds, `where` Clauses & `impl Trait`
//!
//! Key takeaways:
//! 1. **Traits** define shared behavior (similar to interfaces in other languages).
//! 2. Traits can provide **default method implementations** that types may override.
//! 3. **Trait bounds** constrain generics:
//!    - `impl Trait` syntax: concise for simple parameters and return types.
//!    - `<T: TraitA + TraitB>`: needed when two parameters must share the exact same type `T`.
//!    - `where` clauses: keep function signatures readable when bounds grow complex.

use std::fmt::Debug;

/// Shared behavior for any type that can produce a short summary.
pub trait Summarizable {
    /// Required method: every implementor must define this.
    fn author(&self) -> &str;

    /// Default implementation: implementors can use this as-is or override it.
    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.author())
    }
}

#[derive(Debug)]
pub struct Article {
    pub title: String,
    pub writer: String,
}

impl Summarizable for Article {
    fn author(&self) -> &str {
        &self.writer
    }

    fn summarize(&self) -> String {
        format!("'{}' by {}", self.title, self.writer)
    }
}

#[derive(Debug)]
pub struct Note {
    pub owner: String,
    pub body: String,
}

// Uses the default `summarize()` implementation.
impl Summarizable for Note {
    fn author(&self) -> &str {
        &self.owner
    }
}

/// Concise `impl Trait` parameter bound.
pub fn print_summary(item: &impl Summarizable) {
    println!("Summary -> {}", item.summarize());
}

/// `where` clause for multiple bounds without cluttering the signature.
pub fn debug_and_summarize<T>(item: &T) -> String
where
    T: Summarizable + Debug,
{
    format!("{} [debug={item:?}]", item.summarize())
}

/// Returning `impl Trait` hides the concrete return type behind its capability.
pub fn make_default_note(owner: &str) -> impl Summarizable {
    Note {
        owner: owner.to_string(),
        body: String::from("Default note"),
    }
}

pub fn run() {
    println!("\n--- 5.2 Traits, Bounds & impl Trait ---");

    let article = Article {
        title: String::from("Understanding Rust Traits"),
        writer: String::from("Waleed"),
    };
    let note = Note {
        owner: String::from("Ada"),
        body: String::from("Traits are zero-cost"),
    };

    print_summary(&article);
    print_summary(&note);
    println!("{}", debug_and_summarize(&article));

    let generated = make_default_note("System");
    println!("Returned impl Summarizable: {}", generated.summarize());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_custom_and_default_trait_methods() {
        let article = Article {
            title: String::from("Rust"),
            writer: String::from("Waleed"),
        };
        let note = Note {
            owner: String::from("Bob"),
            body: String::from("Hello"),
        };

        assert_eq!(article.summarize(), "'Rust' by Waleed");
        assert_eq!(note.summarize(), "(Read more from Bob...)");
    }

    #[test]
    fn formats_with_where_bounds() {
        let note = make_default_note("Kai");
        assert_eq!(note.author(), "Kai");
    }
}
