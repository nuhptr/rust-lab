mod profiling_and_optimization;
mod wasm_and_python_interop;

/**
Menjalankan seluruh latihan Modul 13 (Profiling, Shipping, WebAssembly & Interop)
secara berurutan untuk domain logistik CXB Parcels.
*/
fn main() {
    println!("=== Latihan 1: Profiling, Pre-Allocation & Zero-Allocation Scanning ===");
    profiling_and_optimization::run_demo();

    println!(
        "\n=== Latihan 2: WASM/FFI Shipping Calculator, Release Packaging & Language Decision ==="
    );
    wasm_and_python_interop::run_demo();
}
