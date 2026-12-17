mod borrowing_and_scope;
mod ownership_and_moves;
mod strings_and_utf8;

/**
 * Titik masuk utama untuk crate `borrowing-and-ownership` (Modul 3, Kuliah 13–20).
 * Menjalankan seluruh demonstrasi kepemilikan memori, peminjaman referensi,
 * siklus hidup `Drop`, serta pengolahan `String` dan UTF-8 pada CXB Parcels.
 */
fn main() {
    println!("=== Latihan 1: Stack vs Heap, Ownership, Move, Copy, dan Clone (Kuliah 13–15) ===");
    ownership_and_moves::run_demo();
    println!();

    println!("=== Latihan 2: Referensi Immutable, Mutable, dan RAII Drop (Kuliah 16–18) ===");
    borrowing_and_scope::run_demo();
    println!();

    println!("=== Latihan 3: String, &str, Slices, dan Teks UTF-8 (Kuliah 19–20) ===");
    strings_and_utf8::run_demo();
}
