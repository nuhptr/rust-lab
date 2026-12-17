# rust-lab

A structured, end-to-end Rust systems engineering lab organized in natural alphabetical order — progressing from memory safety and ownership fundamentals to multithreaded networking, async web services, FFI, and production shipping.

Every crate models real-world logistics workflows for **CXB Parcels** (front-desk intake, hub routing, manifest parsing, TCP parcel scanning, and an async tracking API) with self-contained exercises, Indonesian study notes (`note.md`), and automated unit tests on **Rust 2024**.

## Workspace Architecture

Each top-level directory is an independent binary (or library + binary) crate inside a unified Cargo workspace. Every crate includes:

- `src/main.rs` — deterministic runner executing each topic exercise sequentially.
- `src/*.rs` — modular domain implementations paired with unit tests (`#[cfg(test)]`).
- `note.md` — concise engineering notes, trade-off tables, and common pitfalls in Indonesian.

## Learning Roadmap

| Crate | Focus Area | Key Engineering Concepts |
| --- | --- | --- |
| `basics/` | Core Fundamentals | Memory safety model, compiler pipeline, Cargo, mutability, shadowing, overflow-safe arithmetic, control flow, functions, and deterministic I/O |
| `borrowing-and-ownership/` | Memory & Ownership | Stack vs. heap, move semantics, `Copy` vs. `Clone`, shared & exclusive borrows, RAII (`Drop`), slices, and UTF-8 text handling |
| `custom-types/` | Domain Modeling | Structs, `impl` methods, `#[derive]`, algebraic enums, `match`/`if let`/`let else`, and self-validating newtypes |
| `error-handling/` | Fault Tolerance | `Option` combinators, recoverable `Result` vs. unrecoverable `panic!`, `?` propagation, and structured custom error types |
| `functional-collections/` | Collections & Iterators | `Vec`, `HashMap` entry API, `Fn`/`FnMut`/`FnOnce` closures, custom `Iterator` implementations, and zero-cost pipelines |
| `library-workspaces/` | Modularity & Crates | Module trees, visibility (`pub`, `pub(crate)`, `pub(super)`), library facade design (`lib.rs`), Cargo workspaces, and crate selection |
| `lifetimes-and-traits/` | Abstraction & Zero-Copy | Generics, custom & standard traits, `Deref`/`AsRef`/`Cow`, dynamic dispatch (`dyn`), explicit lifetimes, and zero-copy parsing |
| `practical-cli-and-testing/` | Tooling & Verification | File I/O, JSON serialization (`serde`), pure-Rust CLI argument parsing, `cargo test`, `rustfmt`, Clippy, and `cargo doc` |
| `smart-pointers-and-concurrency/` | Concurrency & Networking | `Box`, `Rc`, `RefCell`, `Cell`, `Weak`, OS threads, `mpsc` channels, `Arc`/`Mutex`/`RwLock`, atomics, deadlock prevention, and TCP server |
| `tokio-and-async/` | Async Systems & APIs | Futures, `async`/`await`, Tokio runtime, avoiding executor blocking, Axum HTTP routing, timeouts, and graceful shutdown |
| `unsafe-ffi-and-macros/` | Low-Level & Metaprogramming | `unsafe` safety invariants, C ABI & FFI (`unsafe extern "C"`), declarative `macro_rules!`, and `rustc` HIR/MIR/LLVM pipeline |
| `wasm-and-shipping/` | Optimization & Delivery | Allocation profiling, release & container packaging, WebAssembly (`wasm32-unknown-unknown`) exports, Python interop, and adoption trade-offs |

## Prerequisites

- **Rust Toolchain**: Stable Rust (Edition 2024) installed via [`rustup`](https://rustup.rs/) with `clippy` and `rustfmt`.
- **Optional WebAssembly Target**: `rustup target add wasm32-unknown-unknown`.

## Commands

Run tests, static analysis, formatting checks, or individual module demos from the workspace root:

```bash
# Run all unit tests across the 12 crates
cargo test --workspace

# Enforce zero Clippy warnings across all targets
cargo clippy --workspace --all-targets -- -D warnings

# Verify formatting
cargo fmt --all -- --check

# Run a specific crate's exercises
cargo run -p basics
cargo run -p tokio-and-async
```

## References

- Curriculum structure inspired by *Rust Full Course* by Cloud X Berry and [The Rust Programming Language](https://doc.rust-lang.org/book/).
