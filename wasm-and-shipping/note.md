# Modul 13: Profiling, Shipping, WebAssembly & Interop (Lectures 64–68)

Modul penutup ini membahas bagaimana membawa kode Rust dari tahap prototipe menuju produksi yang cepat, ramping, dan lintas platform: optimasi performa, distribusi biner & Docker, **WebAssembly (WASM)**, integrasi dengan **Python (PyO3 + Maturin)**, serta kerangka keputusan kapan memilih Rust.

---

## 1. Profiling & Optimasi Performa (Lecture 64)

Aturan pertama optimasi: **ukur terlebih dahulu sebelum mengoptimasi**, dan selalu ukur dengan profil `--release` (karena mode debug tidak menjalankan optimasi LLVM dan menyimpan overflow check penuh).

### Konfigurasi `[profile.release]` yang Direkomendasikan

```toml
[profile.release]
opt-level = 3
lto = "thin"           # Link-Time Optimization lintas crate
codegen-units = 1      # Optimasi lebih agresif (waktu kompilasi sedikit lebih lama)
strip = "symbols"      # Mengecilkan ukuran biner produksi secara signifikan
```

### Sumber Bottleneck Paling Umum & Solusinya

| Bottleneck | Penyebab Umum | Solusi Idiomatik Rust |
| :--- | :--- | :--- |
| Realokasi `Vec` berulang | `Vec::new()` lalu `.push()` ribuan kali | Gunakan `Vec::with_capacity(expected_count)` |
| Alokasi `String` di hot loop | `format!()` atau `.to_string()` di tiap iterasi | Gunakan slice `&str` (*zero-copy*) atau reuse buffer |
| Men-clone data besar | `.clone()` untuk memuaskan borrow checker | Pinjam lewat `&T`, `Cow<'a, str>`, atau `Arc<T>` |
| Evaluasi di mode debug | Benchmark memakai `cargo run` biasa | Gunakan `cargo run --release` atau `criterion` + `flamegraph` |

---

## 2. Shipping Binaries & Multi-Stage Docker Containers (Lecture 65)

Salah satu keunggulan utama Rust adalah menghasilkan **single static binary** tanpa runtime VM. Untuk deployment container produksi, gunakan *multi-stage build* agar image akhir hanya berukuran ~10–30 MB:

```dockerfile
# Stage 1: Builder
FROM rust:1.85-slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release --bin cxb-tracking-server

# Stage 2: Runtime minimal (tanpa compiler & source code)
FROM gcr.io/distroless/cc-debian12
COPY --from=builder /app/target/release/cxb-tracking-server /usr/local/bin/server
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/server"]
```

Manfaat pendekatan ini: permukaan serangan keamanan (*attack surface*) sangat kecil, *cold start* container dalam hitungan milidetik, dan konsumsi RAM sangat rendah dibanding JVM/Node.js.

---

## 3. WebAssembly (`wasm32-unknown-unknown` & `wasm-bindgen`) (Lecture 66)

Rust adalah salah satu bahasa terbaik untuk target **WebAssembly (WASM)** karena tidak membutuhkan runtime garbage collector yang besar di dalam file `.wasm`.

### Alur Kerja Dasar Rust -> WASM

1. Tambahkan target: `rustup target add wasm32-unknown-unknown`
2. Gunakan `wasm-bindgen` + `wasm-pack build --target web` untuk membangkitkan binding TypeScript/JavaScript otomatis.
3. Rancang fungsi inti kalkulasi (seperti kalkulator tarif & berat volumetrik CXB Parcels) sebagai fungsi murni (*pure functions*) bertipe primitif (`u32`, `u64`, `f64`) agar batas memori WASM tetap cepat dan minim serialisasi.

---

## 4. Memanggil Rust dari Python dengan PyO3 & Maturin (Lecture 67)

Banyak tim data/AI menggunakan Python untuk orkestrasi, lalu memindahkan *hot path* komputasi berat (validasi jutaan baris manifes, perhitungan rute, parsing cepat) ke ekstensi Rust melalui **PyO3** dan build tool **Maturin**.

```rust
// Contoh pola PyO3 (di crate cdylib terpisah)
// #[pyfunction]
// fn calculate_shipping_fee_rupiah(weight_grams: u32, distance_km: u32, is_express: bool) -> u64 { ... }
```

- **Kecepatan native**: 10x–100x lebih cepat dari loop Python murni tanpa menulis C/C++ raw yang rentan *segfault*.
- **Distribusi mudah**: `maturin build --release` menghasilkan file `.whl` standar yang bisa di-install lewat `pip` atau `uv`.

---

## 5. Kapan Memilih Rust? (Lecture 68)

Rust bukan peluru perak untuk semua proyek. Pilih bahasa sesuai kebutuhan sistem dan tim:

| Karakteristik Beban Kerja | Pilihan Terbaik | Alasan |
| :--- | :--- | :--- |
| Latensi rendah, throughput tinggi, memori ketat, tanpa pause GC | **Rust** | Zero-cost abstractions, kontrol memori deterministik |
| CLI lintas platform, WebAssembly, ekstensi Python/Node, embedded | **Rust** | Single binary, dukungan WASM & FFI kelas satu |
| CRUD web service standar dengan kecepatan iterasi tim maksimal | **Go / TypeScript** | Waktu kompilasi & kurva belajar lebih singkat |
| Eksplorasi ML/AI, notebook data science, skrip cepat | **Python** | Ekosistem library data paling matang (kombinasikan dengan PyO3 bila butuh kecepatan) |

---

## Jebakan Umum

1. **Mengukur performa tanpa `std::hint::black_box`**: Di mode `--release`, LLVM dapat menghapus seluruh loop benchmark jika hasilnya tidak dipakai.
2. **Mengirim terlalu banyak string kecil melintasi batas WASM/JS atau Python/Rust**: Batas FFI memiliki biaya serialisasi — kirim batch data atau tipe numerik sederhana.
3. **Memakai Rust hanya karena tren**: Pertimbangkan kurva belajar borrow checker dan kecepatan onboarding tim sebelum migrasi total.
