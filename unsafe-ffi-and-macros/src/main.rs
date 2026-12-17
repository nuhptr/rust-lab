mod declarative_macros;
mod unsafe_and_ffi;

/**
Menjalankan seluruh latihan Modul 12 (Unsafe Rust, FFI & Declarative Macros)
secara berurutan untuk domain logistik CXB Parcels.
*/
fn main() {
    println!("=== Latihan 1: Unsafe Safe Abstraction & C FFI ===");
    unsafe_and_ffi::run_demo();

    println!("\n=== Latihan 2: Declarative Macros & Rust Compiler Pipeline ===");
    declarative_macros::run_demo();
}
