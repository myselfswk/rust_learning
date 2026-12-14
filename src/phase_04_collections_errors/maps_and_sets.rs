//! Lesson 4.2: `HashMap<K, V>`, `HashSet<T>`, and the Entry API
//!
//! Key takeaways:
//! 1. `HashMap<K, V>` stores key-value pairs on the heap; keys must implement `Eq + Hash`.
//! 2. Inserting owned values (like `String`) moves them into the map unless cloned/borrowed.
//! 3. The **Entry API** (`.entry(key).or_insert(...)`, `.and_modify(...)`) avoids double
//!    lookups when inserting or updating in place.
//! 4. `HashSet<T>` stores unique values and supports mathematical set operations
//!    (`union`, `intersection`, `difference`).

use std::collections::{HashMap, HashSet};

pub fn run() {
    println!("\n--- 4.2 HashMap, HashSet & Entry API ---");

    // 1. Basic `HashMap` insert and lookup
    let mut ports: HashMap<&str, u16> = HashMap::new();
    ports.insert("http", 80);
    ports.insert("https", 443);

    println!("https port: {:?}", ports.get("https"));
    println!("ssh port: {:?}", ports.get("ssh"));

    // 2. Entry API: insert only if missing, or mutate existing value
    ports.entry("ssh").or_insert(22);
    ports.entry("http").or_insert(8080); // Does NOT overwrite 80
    println!("Ports after entry().or_insert(): http={}, ssh={}", ports["http"], ports["ssh"]);

    // 3. Word frequency counter using `.entry(word).or_insert(0)`
    let counts = count_words("rust is fast and rust is safe");
    println!("Word counts: {counts:?}");

    // 4. `HashSet<T>` for deduplication & set algebra
    let mut tags = HashSet::new();
    let inserted_first = tags.insert("rust");
    let inserted_dup = tags.insert("rust");
    tags.insert("systems");
    println!("Inserted 'rust' first? {inserted_first}, duplicate? {inserted_dup}");

    let a: HashSet<i32> = [1, 2, 3].into_iter().collect();
    let b: HashSet<i32> = [2, 3, 4].into_iter().collect();
    let common: HashSet<i32> = a.intersection(&b).copied().collect();
    println!("Intersection of {{1,2,3}} and {{2,3,4}}: {common:?}");
}

/// Counts whitespace-delimited words using the `HashMap::entry` API.
pub fn count_words(text: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// Returns unique items from `items` while preserving no particular order.
pub fn unique_items(items: &[&str]) -> HashSet<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_word_frequencies() {
        let counts = count_words("go rust go");
        assert_eq!(counts.get("go"), Some(&2));
        assert_eq!(counts.get("rust"), Some(&1));
        assert_eq!(counts.get("python"), None);
    }

    #[test]
    fn deduplicates_with_hashset() {
        let unique = unique_items(&["a", "b", "a", "c", "b"]);
        assert_eq!(unique.len(), 3);
        assert!(unique.contains("a"));
        assert!(unique.contains("b"));
        assert!(unique.contains("c"));
    }
}
