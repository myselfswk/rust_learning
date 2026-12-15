# 🦀 Rust Learning Curriculum (`rust_learning`)

A structured, hands-on, **8-phase Rust learning repository** covering everything from variables and ownership to smart pointers, concurrency, `async`/`await`, declarative macros, and safe `unsafe` abstractions.

Built with **Rust 2024 Edition** and **zero external dependencies**—every example, unit test, integration test, and doc test runs using only the Rust standard library (`std`).

---

## ✨ Features

- **8 Progressive Phases**: Organized from fundamentals to advanced systems programming (see [LEARNING_PLAN.md](LEARNING_PLAN.md)).
- **Self-Contained Lessons**: Each lesson file includes:
  - `//!` module-level takeaways
  - A runnable `pub fn run()` demonstration
  - Documented (`///`) helper functions
  - Inline `#[cfg(test)] mod tests` unit tests
- **Library + Binary Architecture**: `src/lib.rs` exposes all phase modules so `src/main.rs` (CLI runner), `tests/` (integration tests), and `///` doc tests share the same code cleanly.
- **CLI Phase Selector**: Run the entire curriculum or target a single phase from the command line.

---

## 🚀 Quick Start

### Prerequisites

- [Rust toolchain](https://www.rust-lang.org/tools/install) (supporting **Edition 2024** / Rust 1.85+)

### Commands

```bash
# Run all 8 phases in order
cargo run

# Run a specific phase (1 through 8)
cargo run -- 1
cargo run -- 4
cargo run -- 8

# Run all unit tests, integration tests, and doc tests
cargo test

# Check for idiomatic Rust and lint warnings
cargo clippy -- -D warnings
```

---

## 📚 Curriculum Overview

| Phase | Topic | Module | Key Concepts |
| :---: | :--- | :--- | :--- |
| **1** | **Basics & Control Flow** | `src/phase_01_basics/` | `let`/`mut`/`const`, shadowing, scalars, tuples, arrays, expressions vs. statements, `if`/`loop`/`while`/`for`, `match`, guards, `if let`, `while let` |
| **2** | **Ownership, Borrowing & Slices** | `src/phase_02_ownership/` | Ownership rules, stack vs. heap, move semantics, `Copy` vs. `Clone`, `&T` vs. `&mut T`, aliasing XOR mutability, NLL, `&str` & `&[T]` slices |
| **3** | **Structs, Enums & ADTs** | `src/phase_03_structs_enums/` | Named & tuple structs (Newtype), `impl` methods (`Self::new`, `&self`, `&mut self`, `self`), struct update syntax, ADTs, `Option<T>`, `Result<T, E>`, `let ... else`, `?` |
| **4** | **Collections & Error Handling** | `src/phase_04_collections_errors/` | `Vec<T>`, `String` UTF-8 internals, `HashMap<K, V>` entry API, `HashSet<T>`, `panic!` vs. `Result`, `?` + `From`, custom error enums (`Display` + `Error`) |
| **5** | **Generics, Traits & Lifetimes** | `src/phase_05_generics_traits/` | Generic functions/structs/enums, monomorphization, traits & default methods, `impl Trait`, `where` clauses, `Debug`/`Display`/`PartialEq`/`Default`/`From`/`Into`, `'a` lifetimes & elision |
| **6** | **Functional Rust & Iterators** | `src/phase_06_functional_iterators/` | Closures (`Fn`, `FnMut`, `FnOnce`, `move`), custom `Iterator`, lazy evaluation, combinators (`map`, `filter`, `filter_map`, `fold`, `find`, `any`, `all`, `collect`), zero-cost abstractions (`zip`, `windows`) |
| **7** | **Smart Pointers, Testing & Organization** | `src/phase_07_smart_pointers_testing/` | `Box<T>` & recursive types, `Rc<T>` & `RefCell<T>`, `Arc<T>` & `Mutex<T>`, unit tests, integration tests (`tests/`), `///` doc tests, `lib.rs` / `main.rs` split |
| **8** | **Concurrency, Async & Advanced Rust** | `src/phase_08_concurrency_async/` | `std::thread::spawn`, `mpsc` channels, `Send` & `Sync`, `async`/`await` & custom `Future` (`std` `block_on`), `macro_rules!`, safe abstractions over `unsafe` |

---

## 🗂️ Project Structure

```text
rust_learning/
├── Cargo.toml
├── LEARNING_PLAN.md
├── README.md
├── src/
│   ├── lib.rs                              # Library root exposing all phase modules
│   ├── main.rs                             # CLI runner (`cargo run -- <phase>`)
│   ├── phase_01_basics/
│   │   ├── mod.rs
│   │   ├── variables_and_types.rs
│   │   ├── functions_and_expr.rs
│   │   ├── control_flow.rs
│   │   └── pattern_matching.rs
│   ├── phase_02_ownership/
│   │   ├── mod.rs
│   │   ├── ownership_and_moves.rs
│   │   ├── borrowing_and_references.rs
│   │   └── slices.rs
│   ├── phase_03_structs_enums/
│   │   ├── mod.rs
│   │   ├── structs_and_methods.rs
│   │   ├── enums_and_adt.rs
│   │   └── option_and_result.rs
│   ├── phase_04_collections_errors/
│   │   ├── mod.rs
│   │   ├── vectors_and_strings.rs
│   │   ├── maps_and_sets.rs
│   │   ├── panic_vs_result.rs
│   │   └── custom_errors.rs
│   ├── phase_05_generics_traits/
│   │   ├── mod.rs
│   │   ├── generics.rs
│   │   ├── traits_and_bounds.rs
│   │   ├── standard_traits.rs
│   │   └── lifetimes.rs
│   ├── phase_06_functional_iterators/
│   │   ├── mod.rs
│   │   ├── closures_and_capture.rs
│   │   ├── iterator_trait_and_laziness.rs
│   │   ├── combinators.rs
│   │   └── zero_cost_abstractions.rs
│   ├── phase_07_smart_pointers_testing/
│   │   ├── mod.rs
│   │   ├── box_and_recursive_types.rs
│   │   ├── rc_and_refcell.rs
│   │   ├── arc_and_mutex.rs
│   │   └── testing_and_docs.rs
│   └── phase_08_concurrency_async/
│       ├── mod.rs
│       ├── threads_and_channels.rs
│       ├── async_and_futures.rs
│       ├── declarative_macros.rs
│       └── unsafe_abstractions.rs
└── tests/
    └── phase_07_integration.rs             # Integration tests against the public library API
```

---

## 🌿 Branching Convention

Each phase can be developed or studied on its own branch matching its module folder name under `src/`:

- `phase_01_basics`
- `phase_02_ownership`
- `phase_03_structs_enums`
- `phase_04_collections_errors`
- `phase_05_generics_traits`
- `phase_06_functional_iterators`
- `phase_07_smart_pointers_testing`
- `phase_08_concurrency_async`
