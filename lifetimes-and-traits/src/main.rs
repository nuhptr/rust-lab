mod generics_and_traits;
mod lifetimes_and_zero_copy;
mod smart_conversions_and_dyn;

/**
Menjalankan seluruh latihan Modul 8 (Lifetimes & Traits) secara berurutan
untuk mendemonstrasikan generics, traits, smart conversions, dynamic dispatch,
lifetimes, dan zero-copy parsing pada domain CXB Parcels.
*/
fn main() {
    println!("=== Latihan 1: Generics, Traits & Standard Traits ===");
    generics_and_traits::run_demo();

    println!("\n=== Latihan 2: Deref, AsRef, Cow & Dynamic Dispatch (dyn) ===");
    smart_conversions_and_dyn::run_demo();

    println!("\n=== Latihan 3: Lifetimes & Zero-Copy Manifest Parser ===");
    lifetimes_and_zero_copy::run_demo();
}
