mod axum_tracking_api;
mod futures_and_tokio;

/**
Menjalankan seluruh latihan Modul 11 (Tokio & Async Rust) secara berurutan
di atas runtime multi-threaded Tokio.
*/
#[tokio::main]
async fn main() {
    println!("=== Latihan 1: Futures, Tokio Tasks & Pitfalls Async ===");
    futures_and_tokio::run_demo().await;

    println!("\n=== Latihan 2: Axum Tracking API, Timeout & Graceful Shutdown ===");
    axum_tracking_api::run_demo().await;
}
