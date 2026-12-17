# Modul 12: Unsafe Rust, FFI & Macros (Lectures 60–63)

Modul ini membahas sisi paling dalam dari Rust: kapan dan bagaimana menggunakan `unsafe` secara bertanggung jawab, berinteraksi dengan pustaka C melalui **FFI**, metaprogramming dengan **Declarative Macros (`macro_rules!`)**, serta arsitektur internal compiler `rustc`.

---

## 1. Unsafe Rust: 5 Superpowers & Safety Invariants (Lecture 60)

Blok `unsafe` **tidak mematikan borrow checker**. Ia hanya membuka 5 kemampuan khusus (*five superpowers*) yang tidak dapat diverifikasi secara statis oleh compiler:

| # | Kemampuan `unsafe` | Contoh Kasus Nyata |
| :--- | :--- | :--- |
| 1 | Dereference raw pointer (`*const T`, `*mut T`) | Implementasi `slice::split_at_mut`, struktur data graf/linked list |
| 2 | Memanggil fungsi atau metode `unsafe` (termasuk FFI) | Memanggil fungsi C dari `libc` atau driver hardware |
| 3 | Mengakses atau memodifikasi `static mut` | Integrasi interrupt handler pada embedded systems |
| 4 | Mengimplementasikan `unsafe trait` (`Send`, `Sync`) | Membungkus tipe FFI yang dijamin thread-safe oleh dokumentasi C |
| 5 | Mengakses field dari `union` | Parsing protokol biner / interoperabilitas C struct union |

### Prinsip Emas: Safe Abstraction + `// SAFETY:` Comment

Bungkus blok `unsafe` seminimal mungkin di dalam fungsi Rust yang **aman** (*safe API*). Validasi semua prasyarat (misalnya batas indeks `split_index <= slice_length`) sebelum memasuki `unsafe`, lalu dokumentasikan alasan keamanan dengan komentar `// SAFETY:`.

---

## 2. Foreign Function Interface (FFI) dengan C (Lecture 61)

Rust memiliki interoperabilitas *zero-cost* dengan C melalui Application Binary Interface (ABI) `"C"`.

### Pembaruan Rust 2024 Edition untuk FFI

Di Rust 2024, deklarasi blok eksternal dan atribut simbol wajib menuliskan `unsafe` secara eksplisit:

```rust
// Memanggil fungsi dari pustaka C (libc)
unsafe extern "C" {
    fn abs(input_value: std::ffi::c_int) -> std::ffi::c_int;
}

// Mengekspor fungsi Rust agar bisa dipanggil dari C / Python ctypes / Go cgo
#[unsafe(no_mangle)]
pub extern "C" fn cxb_parcel_checksum(weight_grams: u32, zone_code: u32) -> u32 {
    weight_grams.wrapping_mul(31).wrapping_add(zone_code)
}
```

### Aturan Penting FFI

- Gunakan tipe kompatibel C dari `std::ffi` (`c_int`, `c_char`, `CStr`, `CString`).
- Jangan biarkan *panic* Rust melintasi batas `extern "C"` (memicu *Undefined Behavior*).
- Gunakan `#[repr(C)]` pada struct yang dikirim lintas bahasa agar layout memori identik dengan struct C.

---

## 3. Declarative Macros dengan `macro_rules!` (Lecture 62)

Berbeda dari fungsi yang berjalan di *runtime*, macro melakukan ekspansi kode pada saat *compile-time* berdasarkan pencocokan pola token (*pattern matching*).

```rust
macro_rules! parcel_manifest {
    ( $( $tracking_code:expr => $weight_grams:expr ),* $(,)? ) => {
        vec![
            $(
                ManifestEntry {
                    tracking_code: $tracking_code.to_string(),
                    weight_grams: $weight_grams,
                }
            ),*
        ]
    };
}
```

### Fragment Specifiers yang Sering Dipakai

| Specifier | Mencocokkan | Contoh |
| :--- | :--- | :--- |
| `ident` | Nama identifier (fungsi, variabel, tipe) | `lookup_route_hub` |
| `expr` | Ekspresi Rust apa pun | `"CXB-001"`, `1_500 + 200` |
| `ty` | Tipe data | `u32`, `String`, `Vec<u8>` |
| `stmt` | Statement | `let total = 10;` |
| `tt` | Satu *token tree* tunggal | `(a + b)`, `+`, `foo` |

Gunakan macro untuk menghilangkan boilerplate yang tidak bisa diselesaikan oleh fungsi generik atau trait — jangan berlebihan agar pesan error compiler tetap mudah dibaca.

---

## 4. Cara Kerja Rust Compiler (`rustc`) (Lecture 63)

Memahami pipeline `rustc` menjelaskan mengapa Rust bisa cepat sekaligus aman tanpa garbage collector:

```text
Source Code (.rs)
   │
   ▼ Lexing & Parsing + Macro Expansion
AST (Abstract Syntax Tree)
   │
   ▼ Name Resolution & Desugaring (for loop -> loop + match)
HIR (High-Level Intermediate Representation) — Type Checking & Trait Resolution
   │
   ▼ Lowering ke Control-Flow Graph
MIR (Mid-Level Intermediate Representation) — Borrow Checker (NLL) & Optimasi Rust
   │
   ▼ Codegen
LLVM IR — Optimasi agresif (inlining, vectorization, LTO)
   │
   ▼ Target Backend
Machine Code (x86_64, ARM64, wasm32)
```

---

## Jebakan Umum

1. **Aliasing `&mut` di dalam `unsafe`**: Membuat dua `&mut` yang menunjuk ke area memori yang tumpang tindih langsung memicu *Undefined Behavior* (UB), meski program tampak "berjalan baik" di mode debug.
2. **Lupa `#[unsafe(no_mangle)]` saat ekspor FFI**: Tanpa `no_mangle`, compiler mengubah nama simbol (*name mangling*) sehingga linker C tidak dapat menemukan fungsinya.
3. **Macro yang terlalu kompleks**: Jika logika bisa ditulis sebagai fungsi biasa atau trait generik, selalu utamakan fungsi biasa demi kemudahan debugging.
