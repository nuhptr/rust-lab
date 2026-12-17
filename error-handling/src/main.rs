mod custom_errors;
mod option_handling;
mod result_and_propagation;

/**
 * Titik masuk utama Modul 5 (Error Handling) yang menjalankan seluruh latihan
 * penanganan `Option`, `Result`, propagasi `?`, dan `DepotError` kustom secara berurutan.
 */
fn main() {
    println!("=== Latihan 1: Option<T> dan Kombinator (Kuliah 25) ===");
    option_handling::run();

    println!("\n=== Latihan 2: Result<T, E>, panic!, dan Operator ? (Kuliah 26-27) ===");
    result_and_propagation::run();

    println!("\n=== Latihan 3: Custom Error Types dengan Display, Error, dan From (Kuliah 28) ===");
    custom_errors::run();
}
