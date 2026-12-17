mod closures;
mod iterators;
mod vectors_and_maps;

/**
 * Titik masuk utama Modul 6 (Functional & Collections) yang menjalankan latihan
 * `Vec`, `HashMap`, closures (`Fn`/`FnMut`/`FnOnce`), dan pipeline `Iterator`.
 */
fn main() {
    println!("=== Latihan 1: Vec & HashMap Entry API (Kuliah 29-30) ===");
    vectors_and_maps::run();

    println!("\n=== Latihan 2: Closures Fn, FnMut, dan FnOnce (Kuliah 31) ===");
    closures::run();

    println!("\n=== Latihan 3: Custom Iterator & Functional Pipelines (Kuliah 32-33) ===");
    iterators::run();
}
