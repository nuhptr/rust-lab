mod shared_state_and_atomics;
mod smart_pointers;
mod tcp_scanner_server;
mod threads_and_channels;

/**
Menjalankan seluruh latihan Modul 10 (Smart Pointers & Concurrency) secara
berurutan untuk mendemonstrasikan smart pointers, OS threads, channels,
shared state, atomics, deadlock avoidance, dan multi-threaded TCP server.
*/
fn main() {
    println!("=== Latihan 1: Smart Pointers (Box, Rc, RefCell, Cell, Weak) ===");
    smart_pointers::run_demo();

    println!("\n=== Latihan 2: OS Threads & Channels (mpsc Pipeline) ===");
    threads_and_channels::run_demo();

    println!("\n=== Latihan 3: Arc, Mutex, RwLock, Atomics & Deadlock Avoidance ===");
    shared_state_and_atomics::run_demo();

    println!("\n=== Latihan 4: Multi-Threaded Loopback TCP Scanner Server ===");
    tcp_scanner_server::run_demo();
}
