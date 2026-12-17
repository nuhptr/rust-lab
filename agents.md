# agents.md

Project guidance for AI coding agents working in `rust-lab`.

## Project Overview

`rust-lab` is a Cargo workspace (Rust Edition 2024) structured in natural alphabetical order across 12 standalone learning crates modeled around the **CXB Parcels** logistics domain.

## Workspace Layout

- `basics/` — core fundamentals, compiler pipeline, numbers, control flow, deterministic I/O
- `borrowing-and-ownership/` — stack vs. heap, moves, borrowing, `Drop`, slices, UTF-8
- `custom-types/` — structs, enums, pattern matching, self-validating newtypes
- `error-handling/` — `Option`, `Result` vs. `panic!`, `?` operator, custom errors
- `functional-collections/` — `Vec`, `HashMap`, closures, custom iterators
- `library-workspaces/` — module visibility, library facade (`lib.rs`), Cargo workspaces
- `lifetimes-and-traits/` — generics, traits, `Deref`/`AsRef`/`Cow`, `dyn`, zero-copy lifetimes
- `practical-cli-and-testing/` — file I/O, `serde_json`, pure-Rust CLI parsing, unit testing
- `smart-pointers-and-concurrency/` — `Box`/`Rc`/`RefCell`/`Cell`/`Weak`, threads, channels, locks, atomics, TCP server
- `tokio-and-async/` — futures, Tokio runtime, Axum HTTP API, timeouts, graceful shutdown
- `unsafe-ffi-and-macros/` — `unsafe` invariants, C FFI (`unsafe extern "C"`), `macro_rules!`, compiler pipeline
- `wasm-and-shipping/` — profiling, release packaging, WebAssembly exports, Python interop

## Coding Standards

1. **Descriptive Identifiers Only**: Never use single-character or abbreviated variable, parameter, or field names (e.g., use `parcel_weight_grams`, `index`, `sender`, `receiver`, `error`, `buffer`).
2. **Use-Case Doc Comments (`/** ... */`)**: Document every struct, enum, trait, function, and method in clear Indonesian explaining its domain use-case.
3. **Deterministic Execution**: Never block on interactive stdin or bind fixed network ports in demos/tests (use `std::io::Cursor` and ephemeral `127.0.0.1:0` sockets with clean shutdown).
4. **Study Notes**: Keep `note.md` in each crate concise, structured, and written in Indonesian with comparison tables and common pitfalls (*Jebakan Umum*).
5. **Natural Alphabetical Folder Naming**: Never introduce numeric or alphabetical ordering prefixes (`01-`, `a-`).

## Verification Commands

Always run all three checks before committing:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
