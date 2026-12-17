mod control_flow;
mod data_types;
mod functions_and_input;
mod memory_safety_and_tooling;
mod variables_and_numbers;

/**
 * Titik masuk utama untuk crate `basics` (Modul 1 & 2, Kuliah 01–12).
 * Menjalankan seluruh demonstrasi dasar Rust dalam domain logistik CXB Parcels
 * secara berurutan tanpa memblokir input interaktif.
 */
fn main() {
    println!("=== Latihan 1: Keamanan Memori, Kompiler, dan Tooling (Kuliah 01–07) ===");
    memory_safety_and_tooling::run_demo();
    println!();

    println!(
        "=== Latihan 2: Variabel, Mutabilitas, Shadowing, dan Aritmetika Aman (Kuliah 08–09) ==="
    );
    variables_and_numbers::run_demo();
    println!();

    println!("=== Latihan 3: Tipe Data Lengkap (Scalar, Tuple, Array, dan Konversi Aman) ===");
    data_types::run_demo();
    println!();

    println!("=== Latihan 4: Alur Kontrol if, match, loop, while, dan for (Kuliah 10) ===");
    control_flow::run_demo();
    println!();

    println!("=== Latihan 5: Fungsi, Makro, dan Pembacaan Input Pengguna (Kuliah 11–12) ===");
    functions_and_input::run_demo();
}
