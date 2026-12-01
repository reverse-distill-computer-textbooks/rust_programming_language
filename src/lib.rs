//! Self-contained study notes and runnable examples for computer science undergraduates
//! studying *The Rust Programming Language* (2018 print, 2nd Ed. 2022, and 3rd Ed. Official / 2024).

pub mod common;

#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub chapter: &'static str,
    /// Rust editions covered ("2018", "2021", "2024").
    pub editions: &'static [&'static str],
    pub summary: &'static str,
    pub order: u32,
    pub source: &'static str,
    pub doc: &'static str,
    pub demo: fn() -> String,
}

/// (id, title, description) in textbook curriculum order.
pub const CATEGORIES: &[(&str, &str, &str)] = &[
    (
        "basics",
        "1. Foundations & Control Flow (Ch. 1–3)",
        "Toolchain, stack frame mutability vs shadowing, primitive overflow rules, and expression-oriented control flow.",
    ),
    (
        "ownership",
        "2. Ownership, Borrowing & Slices (Ch. 4)",
        "Stack vs heap memory layout, Move vs Copy, Non-Lexical Lifetimes, aliasing XOR mutability, and fat-pointer slices.",
    ),
    (
        "structs_enums",
        "3. Structs, Enums, Patterns & Modules (Ch. 5–7, 18/19)",
        "Memory layout, niche optimization, exhaustive pattern matching, let-else, and crate/module visibility boundaries.",
    ),
    (
        "collections_errors",
        "4. Collections & Error Handling (Ch. 8–9)",
        "Vec reallocation & borrow invalidation, UTF-8 String indexing rules, HashMap entry API, panic! vs Result & ? propagation.",
    ),
    (
        "generics_traits_lifetimes",
        "5. Generics, Traits & Lifetimes (Ch. 10)",
        "Monomorphization, trait bounds, RPIT & 2024 capture rules, lifetime elision rules, and subtyping variance.",
    ),
    (
        "functional_cargo_tests",
        "6. Testing, Closures, Iterators & Cargo (Ch. 11–14)",
        "Automated test organization, Fn/FnMut/FnOnce capture inference, zero-cost iterators, workspaces, and documentation.",
    ),
    (
        "smart_pointers",
        "7. Smart Pointers & Interior Mutability (Ch. 15)",
        "Box<T> recursive types, Deref coercion, Drop order, Rc<T>, RefCell<T> runtime borrow rules, and Weak<T> cycle breaking.",
    ),
    (
        "concurrency_async",
        "8. Concurrency & Async Programming (Ch. 16 & 3e Ch. 17)",
        "Threads, mpsc ownership transfer, Arc<Mutex<T>>, formal Send/Sync bounds, Future polling, Streams, and Pin guarantees.",
    ),
    (
        "advanced_capstone",
        "9. OOP, Unsafe, Macros, Capstone & Editions (Ch. 17–21, App.)",
        "dyn Trait vtables & object safety, unsafe encapsulation invariants, declarative macros, multithreaded ThreadPool server, and 2018/2021/2024 deltas.",
    ),
];

pub mod topics {
    include!(concat!(env!("OUT_DIR"), "/topic_mods.rs"));
}

pub mod registry {
    use super::{topics, Entry};
    include!(concat!(env!("OUT_DIR"), "/registry.rs"));

    pub fn sorted() -> Vec<Entry> {
        let mut v: Vec<Entry> = ENTRIES.to_vec();
        let pos = |c: &str| crate::CATEGORIES.iter().position(|x| x.0 == c).unwrap_or(usize::MAX);
        v.sort_by_key(|e| (pos(e.category), e.order, e.id));
        v
    }
}
