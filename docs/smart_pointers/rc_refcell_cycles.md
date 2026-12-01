# Rc<T>, RefCell<T> Interior Mutability & Weak<T> Cycle Breaking

*Covers Ch. 15.4–15.6 across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Compile-time single ownership (`Box<T>`) cannot directly model graphs, shared read-only DAGs, or parent-child trees where multiple owners point to one node. Rust provides composable smart pointers for those cases:

- **`Rc<T>` (Reference Counted):** Single-threaded **multiple ownership** via immutable shared borrows (`Clone` increments `strong_count` in $O(1)$ without deep-copying heap data). Data is freed when `strong_count == 0`.
- **`RefCell<T>` (Interior Mutability):** Mutates inner data even through an immutable `&RefCell<T>` by moving Rust's **aliasing XOR mutability check from compile time to runtime!** Violating the rule (e.g., two active `borrow_mut()`) triggers a **runtime panic** rather than a compile error.
- **`Weak<T>` (`Rc::downgrade`):** Non-owning weak pointer (`weak_count`) preventing reference-count **cycles** that would otherwise leak memory permanently!

## Smart Pointer Comparison Table (Memorize for Exams!)

| Smart Pointer | Ownership Count | Thread-Safe? | Mutability Check | Cycle Risk? |
| --- | --- | --- | --- | --- |
| `Box<T>` | Single owner | If `T` is `Send`/`Sync` | Compile time | Impossible |
| `Rc<T>` | Multiple owners (`strong_count`) | **NO** (`!Send + !Sync`) | Immutable only (`&T`) | Yes if paired with `RefCell`! |
| `RefCell<T>` | Single owner | **NO (`!Sync`)** | **Runtime** (`borrow()` / `borrow_mut()`) | Yes inside `Rc` cycles |
| `Rc<RefCell<T>>` | Multiple owners + mutation | **NO** | **Runtime** | Yes! Use `Weak<T>` for back-edges |
| `Arc<Mutex<T>>` | Multiple owners + mutation | **YES (`Send + Sync`)** | Runtime OS/atomic lock | Deadlock if lock ordering cycles |

## Memory & Cycle Prevention Diagram

```diagram
  Parent (branch: Rc<TreeNode>) ──strong Rc──▶ Child (leaf: Rc<TreeNode>)
               ▲                                      │
               └────────── Weak<TreeNode> ────────────┘  (weak_count only! Does NOT keep Parent alive)
```

- When `branch` drops: `branch`'s `strong_count` reaches `0`, so `branch` **deallocates cleanly** even though `leaf.parent` still holds a `Weak<TreeNode>`!
- Calling `leaf.parent.borrow().upgrade()` returns `Option<Rc<TreeNode>>`: `Some(rc)` while `branch` lives, and `None` cleanly after `branch` drops — **no dangling pointer, no memory leak!**

## Worked Walkthrough (`rc_refcell_cycles.rs`)

In [the source module](#/rc_refcell_cycles?tab=source):
1. `RecordingMessenger` implements `Messenger::send(&self, msg: &str)` — notice the trait requires **immutable `&self`**, yet `.sent.borrow_mut().push(...)` mutates the log cleanly via interior mutability!
2. `TreeNode` holds `children: RefCell<Vec<Rc<TreeNode>>>` (owning edges down) and `parent: RefCell<Weak<TreeNode>>` (non-owning edge up).
3. `trace_tree_counts()` verifies `Rc::strong_count(&leaf)` returns to `1` and `leaf.parent.borrow().upgrade()` becomes `None` immediately when `branch` drops at `}`.
4. `refcell_double_mutable_borrow_panics_at_runtime` verifies `#[should_panic(expected = "already borrowed")]` when two `RefMut` guards exist at once.

See [Send & Sync Marker Traits](#/send_sync_marker_traits) to understand why `Rc` and `RefCell` cannot cross thread boundaries.

## Common Exam Pitfalls ("Will It Compile?" vs "Will It Panic?")

1. **Expecting `RefCell` double `borrow_mut()` to fail compilation:** It **COMPILES** cleanly! It **PANICS AT RUNTIME** when the second `borrow_mut()` runs while the first `RefMut` guard is still in scope.
2. **Creating an `Rc<RefCell<Node>>` two-way strong cycle:** Both `a.next = Some(Rc::clone(&b))` and `b.next = Some(Rc::clone(&a))` stay at `strong_count == 1` when `a` and `b` leave scope, causing a deterministic **memory leak** (safe under Rust's definition of memory safety, still a bug!). Always make non-owning back-links `Weak<T>`.
3. **Always preferring `Rc::clone(&a)` over `a.clone()`:** Emphasizes $O(1)$ reference-count increment rather than deep heap duplication.

## Exam Practice Questions

1. **Question:** What happens at compile time vs runtime when two active `borrow()` guards exist simultaneously on one `RefCell<i32>`? What about one `borrow()` + one `borrow_mut()` in the same scope?
<details><summary>Show Answer &amp; Explanation</summary>

Both compile cleanly because `RefCell` defers borrow checking to runtime.
- **Two `borrow()` guards simultaneously:** Succeeds! Multiple shared readers (`&T`) are allowed at the same time.
- **One `borrow()` + one `borrow_mut()` simultaneously:** **Panics at runtime** (`already borrowed: BorrowMutError`) because shared aliasing (`Ref`) and exclusive mutability (`RefMut`) cannot coexist.

</details>

2. **Question:** In a doubly linked tree (`parent` <-> `child`), why should `parent -> children` store `Rc<Node>` while `child -> parent` stores `Weak<Node>` instead of `Rc<Node>`? How does a caller safely read the parent from a `Weak<Node>`?
<details><summary>Show Answer &amp; Explanation</summary>

A parent owns its children (`strong_count` keeps children alive), whereas a child must not keep an otherwise-dropped parent alive — using `Rc` in both directions would create a strong reference cycle where `strong_count` never drops to `0`, leaking both nodes. To read from `Weak<Node>`, call `.upgrade()`, which atomically checks `strong_count > 0` and returns `Option<Rc<Node>>` (`Some` if alive, `None` if already dropped).

</details>
