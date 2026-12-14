# Rust Learning Curriculum & Implementation Plan

A structured, phase-by-phase guide to learning Rust from fundamentals to advanced systems programming.  
Each phase lives in its own module under `src/` with teaching comments, runnable examples, and unit tests.

---

## Quick Commands

```zsh
cargo run               # Run all implemented phases
cargo run -- 1          # Run only Phase 1 (supports 1, 2, 3...)
cargo test              # Run all unit tests across all phases
cargo clippy -- -D warnings  # Check for idiomatic Rust & lint warnings
```

---

## Progress Overview

| Phase | Topic | Status | Module |
| :--- | :--- | :--- | :--- |
| **Phase 1** | Basics & Control Flow | ✅ Completed | `src/phase_01_basics/` |
| **Phase 2** | Ownership, Borrowing & Slices | ✅ Completed | `src/phase_02_ownership/` |
| **Phase 3** | Structs, Enums & Algebraic Data Types | ✅ Completed | `src/phase_03_structs_enums/` |
| **Phase 4** | Collections & Error Handling | ✅ Completed | `src/phase_04_collections_errors/` |
| **Phase 5** | Generics, Traits & Lifetimes | ✅ Completed | `src/phase_05_generics_traits/` |
| **Phase 6** | Functional Rust & Iterators | ✅ Completed | `src/phase_06_functional_iterators/` |
| **Phase 7** | Smart Pointers, Testing & Modules | ✅ Completed | `src/phase_07_smart_pointers_testing/` |
| **Phase 8** | Concurrency, Async & Advanced Rust | ✅ Completed | `src/phase_08_concurrency_async/` |

---

## Detailed Phase Breakdown

### Phase 1: Basics & Control Flow ✅
- `src/phase_01_basics/variables_and_types.rs` — `let`, `mut`, `const`, shadowing, scalar types, tuples, arrays
- `src/phase_01_basics/functions_and_expr.rs` — Statements vs. expressions, implicit returns, early `return`
- `src/phase_01_basics/control_flow.rs` — `if`/`else` (as expressions), `loop` (break values & labels), `while`, `for`, ranges (`1..4`, `1..=4`)
- `src/phase_01_basics/pattern_matching.rs` — `match` (exhaustive `switch`), OR patterns (`|`), range patterns, guards (`if`), `if let`, `while let`

### Phase 2: Ownership, Borrowing & Slices ✅
- `src/phase_02_ownership/ownership_and_moves.rs` — Stack vs. Heap, the 3 ownership rules, move semantics, `Copy` vs. `.clone()`
- `src/phase_02_ownership/borrowing_and_references.rs` — Shared (`&T`) vs. exclusive mutable (`&mut T`) borrows, aliasing XOR mutability, Non-Lexical Lifetimes (NLL)
- `src/phase_02_ownership/slices.rs` — String slices (`&str`), array/vector slices (`&[T]`, `&mut [T]`), idiomatic slice parameters

### Phase 3: Structs, Enums & Algebraic Data Types ✅
- `src/phase_03_structs_enums/structs_and_methods.rs` — Named structs, tuple structs (newtype pattern), struct update syntax, `impl` methods (`Self::new`, `&self`, `&mut self`, `self`)
- `src/phase_03_structs_enums/enums_and_adt.rs` — Enums with attached data, enum methods, exhaustive `match` destructuring
- `src/phase_03_structs_enums/option_and_result.rs` — `Option<T>` (no `null` in Rust), `Result<T, E>`, combinators, `let ... else`, `?` propagation

### Phase 4: Collections & Error Handling ✅
- `src/phase_04_collections_errors/vectors_and_strings.rs` — `Vec<T>`, safe `.get()` indexing, `String` vs. `&str` (UTF-8 byte vs. `char` internals)
- `src/phase_04_collections_errors/maps_and_sets.rs` — `HashMap<K, V>`, `HashSet<T>`, entry API (`or_insert`), set operations
- `src/phase_04_collections_errors/panic_vs_result.rs` — `panic!` vs. recoverable `Result<T, E>`, `?` propagation, `From` error conversions
- `src/phase_04_collections_errors/custom_errors.rs` — Custom error enums implementing `std::fmt::Display`, `std::error::Error` (`source()`), and `From`

### Phase 5: Generics, Traits & Lifetimes ✅
- `src/phase_05_generics_traits/generics.rs` — Generic functions (`largest<T: PartialOrd>`), structs (`Point<T, U>` + specialized `impl`), and enums (`ApiResponse<T>`)
- `src/phase_05_generics_traits/traits_and_bounds.rs` — Defining `Summarizable` with default methods, `impl Trait`, trait bounds, and `where` clauses
- `src/phase_05_generics_traits/standard_traits.rs` — `Debug`, `Display`, `PartialEq`, `Default` (`..Default::default()`), and `From`/`Into`
- `src/phase_05_generics_traits/lifetimes.rs` — Explicit `'a` lifetimes in functions (`longest<'a>`) and structs (`Excerpt<'a>`), elision rules, and `'static`

### Phase 6: Functional Rust & Iterators ✅
- `src/phase_06_functional_iterators/closures_and_capture.rs` — Closures (`|x| x + 1`), `Fn`, `FnMut`, `FnOnce`, and `move` captures
- `src/phase_06_functional_iterators/iterator_trait_and_laziness.rs` — Custom `Iterator` (`Countdown`), `.iter()`/`.iter_mut()`/`.into_iter()`, and lazy evaluation
- `src/phase_06_functional_iterators/combinators.rs` — `map`, `filter`, `filter_map`, `fold`, `find`, `any`, `all`, and `collect` (`Vec`, `HashMap`, `Result`)
- `src/phase_06_functional_iterators/zero_cost_abstractions.rs` — Iterator chains (`zip`, `windows`) vs. manual index loops

### Phase 7: Smart Pointers, Testing & Project Organization ✅
- `src/lib.rs` + `tests/phase_07_integration.rs` — Library/binary crate split enabling integration & doc tests
- `src/phase_07_smart_pointers_testing/box_and_recursive_types.rs` — `Box<T>` heap allocation and recursive `IntList`
- `src/phase_07_smart_pointers_testing/rc_and_refcell.rs` — `Rc<T>` shared ownership and `RefCell<T>` interior mutability (`SharedLog`)
- `src/phase_07_smart_pointers_testing/arc_and_mutex.rs` — Thread-safe `Arc<Mutex<T>>` counter across `std::thread::spawn`
- `src/phase_07_smart_pointers_testing/testing_and_docs.rs` — Unit tests, integration tests (`tests/`), and runnable `///` doc tests

### Phase 8: Concurrency, Async & Advanced Rust ✅
- `src/phase_08_concurrency_async/threads_and_channels.rs` — `std::thread::spawn`, `mpsc` channels, and `Send` / `Sync` marker traits
- `src/phase_08_concurrency_async/async_and_futures.rs` — `async` / `.await`, custom `Future` (`CountdownFuture`), and a minimal `std` `block_on` poller
- `src/phase_08_concurrency_async/declarative_macros.rs` — Declarative `macro_rules!` (`string_map!` and variadic `max_of!`)
- `src/phase_08_concurrency_async/unsafe_abstractions.rs` — Safe `safe_split_at_mut` abstraction over `unsafe` raw pointer slicing with `// SAFETY:` invariants

---

## How to Continue on Your New PC
1. Open the `rust_learning` folder in your editor/IDE.
2. Run `cargo test` to verify all existing lessons pass.
3. All 8 phases are complete! Run `cargo run` to execute the full curriculum or `cargo test` to run all unit, integration, and doc tests.
