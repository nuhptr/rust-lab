mod cli_parser;
mod files_and_serde;
mod testing_and_quality;

/**
Menjalankan seluruh latihan Modul 9 (Practical CLI & Testing) secara berurutan
untuk mendemonstrasikan serialisasi JSON, parser CLI `cxb-desk`, kalkulator tarif
yang teruji, serta daftar periksa kualitas kode Rust.
*/
fn main() {
    println!("=== Latihan 1: File I/O & Serialisasi JSON (serde) ===");
    files_and_serde::run_demo();

    println!("\n=== Latihan 2: Parser CLI murni Rust (cxb-desk) ===");
    cli_parser::run_demo();

    println!("\n=== Latihan 3: Testing, Boundary Cases & Quality Gates ===");
    testing_and_quality::run_demo();
}
