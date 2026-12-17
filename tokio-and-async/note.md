# Modul 11: Tokio & Async Rust (Lectures 55–59)

Modul ini membahas pemrograman asinkron (*asynchronous programming*) di Rust menggunakan `Future`, runtime **Tokio**, jebakan umum async, hingga membangun Web API pelacakan paket CXB Parcels dengan **Axum**, timeout, dan *graceful shutdown*.

---

## 1. Futures dan `async` / `await` (Lecture 55)

Di Rust, sebuah fungsi `async fn` **tidak langsung mengeksekusi kode** saat dipanggil. Ia mengembalikan nilai yang mengimplementasikan trait `std::future::Future`.

```rust
pub trait Future {
    type Output;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output>;
}
```

### Karakteristik Utama `Future` di Rust

| Aspek | Rust `Future` | JavaScript `Promise` / Go Goroutine |
| :--- | :--- | :--- |
| Model eksekusi | **Lazy (pull-based)** — harus di-`poll` oleh runtime | **Eager (push-based)** — langsung berjalan saat dibuat |
| Pembatalan (*cancellation*) | Cukup *drop* `Future` (zero-cost) | Perlu `AbortController` atau `context.Context` |
| Alokasi memori | State machine di stack (tanpa alokasi heap otomatis) | Alokasi heap untuk objek Promise / stack goroutine |
| Runtime bawaan | Tidak ada di `std` — pilih Tokio, smol, atau Embassy | Bawaan di bahasa / VM |

Saat kita menulis `.await`, compiler mengubah fungsi `async` menjadi *state machine* yang menangguhkan eksekusi (*yield*) setiap kali I/O belum siap, sehingga satu thread OS dapat melayani ribuan permintaan pelacakan paket secara bersamaan.

---

## 2. Tokio Runtime: `join!`, `spawn`, dan `spawn_blocking` (Lecture 56)

**Tokio** adalah runtime async paling populer di ekosistem Rust. Ia menyediakan *multi-threaded work-stealing executor*, timer, I/O jaringan non-blocking, serta primitif sinkronisasi.

```rust
#[tokio::main]
async fn main() {
    let (warehouse_status, courier_status) = tokio::join!(
        fetch_warehouse_status(),
        fetch_courier_status(),
    );
    println!("{warehouse_status} | {courier_status}");
}
```

### Perbandingan Primitif Konkurensi Tokio

| Primitif | Kapan Digunakan | Catatan Penting |
| :--- | :--- | :--- |
| `tokio::join!` | Menjalankan beberapa Future bersamaan di task yang sama | Tidak butuh `'static` atau `Send`, menunggu semuanya selesai |
| `tokio::spawn` | Menjalankan task independen di background worker Tokio | Future wajib `'static + Send`, mengembalikan `JoinHandle` |
| `tokio::task::spawn_blocking` | Menjalankan operasi CPU-berat atau I/O sinkron (blocking) | Dijalankan di thread pool terpisah agar worker async tidak macet |
| `tokio::select!` | Membalap beberapa Future (ambil yang selesai paling cepat) | Future lain yang kalah akan langsung di-drop (dibatalkan) |

---

## 3. Jebakan Umum Async Rust (Lecture 57)

### Jebakan 1: Memblokir Executor dengan Operasi Sinkron

Memanggil `std::thread::sleep` atau komputasi CPU berat secara langsung di dalam `async fn` akan membekukan thread worker Tokio, sehingga ratusan task lain tidak bisa di-`poll`.

- **Salah**: `std::thread::sleep(Duration::from_secs(2));` di dalam `async fn`.
- **Benar (tunggu waktu)**: `tokio::time::sleep(Duration::from_secs(2)).await;`
- **Benar (CPU/blocking I/O)**: bungkus dengan `tokio::task::spawn_blocking(|| ...).await`.

### Jebakan 2: Memegang `std::sync::MutexGuard` Melewati `.await`

`std::sync::MutexGuard` tidak mengimplementasikan `Send` dan dapat menyebabkan *deadlock* jika thread worker berpindah task saat `.await`.

```rust
// BENAR: Batasi scope lock agar guard langsung di-drop sebelum .await
let current_count = {
    let guard = shared_counter.lock().expect("lock valid");
    *guard
};

tokio::time::sleep(Duration::from_millis(10)).await;
```

Jika memang harus menahan lock melewati `.await` (misalnya melindungi koneksi jaringan), gunakan `tokio::sync::Mutex` — namun untuk operasi memori singkat, `std::sync::Mutex` dengan scope kecil jauh lebih cepat.

---

## 4. Web API dengan Axum (Lecture 58)

**Axum** adalah web framework ergonomis buatan tim Tokio yang memanfaatkan sistem tipe Rust melalui *extractors* (`State`, `Path`, `Json`) dan *handlers*.

```rust
let router = Router::new()
    .route("/health", get(health_check_handler))
    .route("/parcels/{tracking_code}", get(get_parcel_status_handler))
    .with_state(shared_state);
```

> Catatan Axum 0.8: Parameter path menggunakan sintaks kurung kurawal `{tracking_code}`, bukan `:tracking_code`.

### Keunggulan Axum untuk Layanan CXB Parcels

1. **Type-safe extractors**: Kegagalan parsing JSON atau path otomatis menghasilkan respons HTTP `400 Bad Request` yang terstruktur.
2. **Kompatibel penuh dengan ekosistem Tower**: Mudah menambahkan middleware timeout, rate limiting, CORS, dan tracing.
3. **Zero macro magic**: Routing dan handler adalah fungsi Rust biasa yang mudah diuji secara terisolasi.

### Dependency Inversion pada Handler Axum (`Arc<dyn ParcelTrackingRepository>`)

Alih-alih menanamkan struktur penyimpanan konkret seperti `Arc<HashMap<...>>` langsung ke dalam `TrackingApiState`, simpan abstraksi trait yang sempit dan aman lintas thread:

```rust
pub trait ParcelTrackingRepository: Send + Sync {
    fn find_by_tracking_code(&self, tracking_code: &str) -> Option<ParcelTrackingResponse>;
    fn count_registered_parcels(&self) -> usize;
}

#[derive(Clone)]
pub struct TrackingApiState {
    pub parcel_repository: Arc<dyn ParcelTrackingRepository>,
}
```

Dengan pola ini (**DIP & OCP**), handler Axum tidak perlu diubah saat sumber data berganti dari `InMemoryParcelRepository` ke PostgreSQL, Redis, atau `StubParcelRepository` di dalam unit test.

---

## 5. Tracing, Timeout, dan Graceful Shutdown (Lecture 59)

Layanan produksi wajib tangguh terhadap beban tak terduga dan pembaruan deployment tanpa memutus permintaan yang sedang berjalan.

1. **Structured Tracing**: Di produksi, gunakan crate `tracing` + `tracing-subscriber` untuk mencatat *span* dan *event* terstruktur per request (tracking code, latency, status code).
2. **Timeout (`tokio::time::timeout`)**: Bungkus panggilan eksternal atau database agar request lambat segera gagal dengan batas waktu jelas daripada menumpuk memori.
3. **Graceful Shutdown**: Gunakan `axum::serve(listener, router).with_graceful_shutdown(shutdown_signal)` (misalnya dari `tokio::signal::ctrl_c()` atau `oneshot::Receiver`) agar server berhenti menerima koneksi baru tetapi tetap menuntaskan request yang sedang diproses.

---

## Jebakan Umum (Ringkasan Cepat)

- **Lupa `.await`**: Compiler memberi peringatan `futures do nothing unless you .await or poll them`.
- **Spawn tanpa menangani `JoinHandle`**: Panic di dalam `tokio::spawn` tidak langsung menghentikan program utama kecuali `JoinHandle` di-`.await`.
- **Bind ke port tetap di unit test**: Selalu gunakan `127.0.0.1:0` (ephemeral port) agar tes paralel tidak pernah bentrok port (`Address already in use`).
