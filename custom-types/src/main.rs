mod enums_and_matching;
mod self_validating_types;
mod structs_and_methods;

/**
 * Titik masuk utama untuk crate `custom-types` (Modul 4, Kuliah 21–24).
 * Menjalankan demonstrasi `struct`, metode `impl`, `enum` berdata, pencocokan pola
 * modern, serta tipe domain validasi mandiri (*newtype*) untuk CXB Parcels.
 */
fn main() {
    println!("=== Latihan 1: Struct, Blok impl, dan #[derive] (Kuliah 21) ===");
    structs_and_methods::run_demo();
    println!();

    println!("=== Latihan 2: Enum Berdata, match, if let, dan let else (Kuliah 22–23) ===");
    enums_and_matching::run_demo();
    println!();

    println!("=== Latihan 3: Tipe Domain Validasi Mandiri / Newtype Pattern (Kuliah 24) ===");
    self_validating_types::run_demo();
}
