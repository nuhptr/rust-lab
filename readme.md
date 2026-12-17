# rust-lab

Structured Rust learning lab organized in natural alphabetical order matching the progression from core fundamentals and ownership to async systems, unsafe FFI, and production shipping — built around the **CXB Parcels** domain inspired by [RUST Full Course in 4 Hours \[FREE\]](https://www.youtube.com/watch?v=7eInvwz7m7U) by **Cloud X Berry**.

## Learning Roadmap

| Folder | Course Modules | Topics Covered |
| --- | --- | --- |
| `basics/` | Modules 1–2 | Memory safety, compiler pipeline, Cargo, variables, mutability, shadowing, numbers, control flow, functions, macros, and input |
| `borrowing-and-ownership/` | Module 3 | Stack vs. heap, ownership rules, moves, `Copy` vs. `Clone`, borrowing, mutable references, `Drop`, `String` vs. `&str`, slices, and UTF-8 |
| `custom-types/` | Module 4 | Structs, `impl` methods, `#[derive]`, enums with data, `match`/`if let`/`let else`, and self-validating domain types |
| `error-handling/` | Module 5 | `Option` instead of `null`, `Result` vs. `panic!`, `?` operator, and custom error types |
| `functional-collections/` | Module 6 | `Vec`, `HashMap`, closures, iterators, and composable iterator pipelines |
| `library-workspaces/` | Module 7 | Module tree, visibility/privacy, library vs. binary crates, Cargo workspaces, and `crates.io` |
| `lifetimes-and-traits/` | Module 8 | Generics, traits, standard traits, `Deref`/`AsRef`/`Cow`, trait objects (`dyn`), lifetimes, and zero-copy parsing |
| `practical-cli-and-testing/` | Module 9 | File I/O, JSON serialization with `serde`, CLI argument parsing, `cargo test`, `rustfmt`, Clippy, and `cargo doc` |
| `smart-pointers-and-concurrency/` | Module 10 | `Box`, `Rc`, `RefCell`, `Cell`, `Weak`, OS threads, channels, `Arc`/`Mutex`, `RwLock`, atomics, deadlock avoidance, and TCP servers |
| `tokio-and-async/` | Module 11 | Futures, `async`/`await`, Tokio runtime, common async pitfalls, Axum web APIs, timeouts, and graceful shutdown |
| `unsafe-ffi-and-macros/` | Module 12 | `unsafe` Rust invariants, C FFI (`extern "C"`), declarative `macro_rules!`, and compiler internals |
| `wasm-and-shipping/` | Module 13 | Profiling & optimization, release builds & containers, WebAssembly architecture, Python interop, and Rust adoption trade-offs |

## Full Course Syllabus

Source: **Cloud X Berry** — [RUST Full Course in 4 Hours \[FREE\]](https://www.youtube.com/watch?v=7eInvwz7m7U) (13 Modules · 68 Lectures · 4h 30m)

### 1. `basics/` — Getting Started & Rust Basics

**Module 1: Getting Started with Rust (`03:07`)**
- `03:56` — Lecture 01: Why Rust: Memory Safety
- `07:47` — Lecture 02: From Source Code to Executable
- `10:00` — Lecture 03: Terminal Basics
- `13:48` — Lecture 04: Installing Rust with `rustup`
- `17:32` — Lecture 05: Code Editors for Rust
- `20:43` — Lecture 06: Cargo: Build Tool & Package Manager
- `24:21` — Lecture 07: Reading Compiler Errors
- `27:59` — Module 1 Recap

**Module 2: Rust Basics (`29:18`)**
- `29:54` — Lecture 08: Variables, Mutability & Shadowing
- `33:37` — Lecture 09: Number Types & Overflow
- `37:28` — Lecture 10: `if`, `match` & Loops
- `41:05` — Lecture 11: Functions & Macros
- `44:54` — Lecture 12: Reading User Input
- `47:53` — Module 2 Recap

### 2. `borrowing-and-ownership/` — Ownership

**Module 3: Ownership (`49:00`)**
- `49:39` — Lecture 13: The Stack & the Heap
- `52:19` — Lecture 14: Ownership Rules & Moves
- `55:29` — Lecture 15: `Copy` vs. `Clone`
- `57:36` — Lecture 16: Borrowing & References
- `1:00:31` — Lecture 17: Mutable References
- `1:03:29` — Lecture 18: `Drop` & Scope
- `1:05:50` — Lecture 19: `String` vs. `&str` & Slices
- `1:08:50` — Lecture 20: UTF-8 Text
- `1:11:59` — Module 3 Recap

### 3. `custom-types/` — Structs & Enums

**Module 4: Structs & Enums (`1:13:04`)**
- `1:13:39` — Lecture 21: Structs, Methods & `derive`
- `1:17:37` — Lecture 22: Enums with Data
- `1:21:29` — Lecture 23: `match`, `if let` & `let else`
- `1:25:14` — Lecture 24: Types That Validate Themselves
- `1:29:09` — Module 4 Recap

### 4. `error-handling/` — Error Handling

**Module 5: Error Handling (`1:30:15`)**
- `1:30:50` — Lecture 25: `Option` Instead of `Null`
- `1:34:09` — Lecture 26: `Result` & When to Panic
- `1:38:00` — Lecture 27: The `?` Operator
- `1:41:05` — Lecture 28: Custom Error Types
- `1:45:03` — Module 5 Recap

### 5. `functional-collections/` — Collections & Iterators

**Module 6: Collections & Iterators (`1:46:04`)**
- `1:46:34` — Lecture 29: `Vec`
- `1:49:58` — Lecture 30: `HashMap`
- `1:53:42` — Lecture 31: Closures
- `1:56:50` — Lecture 32: Iterators
- `2:00:09` — Lecture 33: Iterator Methods
- `2:03:32` — Module 6 Recap

### 6. `library-workspaces/` — Modules, Crates & Workspaces

**Module 7: Modules, Crates & Workspaces (`2:04:37`)**
- `2:05:15` — Lecture 34: Modules & Privacy
- `2:09:16` — Lecture 35: Libraries & Workspaces
- `2:13:21` — Lecture 36: Crates from `crates.io`
- `2:17:24` — Module 7 Recap

### 7. `lifetimes-and-traits/` — Generics, Traits & Lifetimes

**Module 8: Generics, Traits & Lifetimes (`2:18:23`)**
- `2:19:06` — Lecture 37: Generics
- `2:23:05` — Lecture 38: Traits
- `2:26:48` — Lecture 39: Standard Traits
- `2:30:45` — Lecture 40: `Deref`, `AsRef` & `Cow`
- `2:34:27` — Lecture 41: Trait Objects & `dyn`
- `2:38:15` — Lecture 42: Lifetimes
- `2:41:52` — Lecture 43: Zero-Copy Parsing with Lifetimes
- `2:45:44` — Module 8 Recap

### 8. `practical-cli-and-testing/` — Files, CLIs & Testing

**Module 9: Files, CLIs & Testing (`2:46:50`)**
- `2:47:29` — Lecture 44: Files & JSON with `serde`
- `2:51:34` — Lecture 45: Building a CLI Tool
- `2:55:32` — Lecture 46: Testing with `cargo test`
- `2:59:24` — Lecture 47: `rustfmt`, Clippy & `cargo doc`
- `3:02:53` — Module 9 Recap

### 9. `smart-pointers-and-concurrency/` — Smart Pointers & Concurrency

**Module 10: Smart Pointers & Concurrency (`3:03:56`)**
- `3:04:34` — Lecture 48: `Box` & `Rc`
- `3:08:09` — Lecture 49: `RefCell`, `Cell` & `Weak`
- `3:11:59` — Lecture 50: Threads
- `3:15:40` — Lecture 51: Channels
- `3:19:34` — Lecture 52: `Arc` & `Mutex`
- `3:22:59` — Lecture 53: `RwLock`, Atomics & Deadlocks
- `3:26:50` — Lecture 54: A TCP Server
- `3:30:47` — Module 10 Recap

### 10. `tokio-and-async/` — Async Rust

**Module 11: Async Rust (`3:31:49`)**
- `3:32:25` — Lecture 55: Futures & `async`/`await`
- `3:36:06` — Lecture 56: The Tokio Runtime
- `3:39:52` — Lecture 57: Common Async Mistakes
- `3:43:50` — Lecture 58: Web APIs with Axum
- `3:47:50` — Lecture 59: Tracing, Timeouts & Graceful Shutdown
- `3:51:51` — Module 11 Recap

### 11. `unsafe-ffi-and-macros/` — Unsafe, FFI & Macros

**Module 12: Unsafe, FFI & Macros (`3:52:53`)**
- `3:53:26` — Lecture 60: Unsafe Rust
- `3:57:22` — Lecture 61: Calling C with FFI
- `4:01:25` — Lecture 62: Declarative Macros
- `4:05:17` — Lecture 63: How the Compiler Works
- `4:09:00` — Module 12 Recap

### 12. `wasm-and-shipping/` — Performance & Shipping

**Module 13: Performance & Shipping (`4:10:06`)**
- `4:10:42` — Lecture 64: Profiling & Optimization
- `4:14:33` — Lecture 65: Shipping Binaries & Containers
- `4:18:39` — Lecture 66: Rust in the Browser with WebAssembly
- `4:22:29` — Lecture 67: Calling Rust from Python
- `4:26:15` — Lecture 68: When to Choose Rust
- `4:29:52` — Module 13 Recap

## Commands

Run tests, lints, formatting, and individual crates from the repository root:

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo run -p basics
```
