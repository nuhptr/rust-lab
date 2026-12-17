# Modul 9: Practical CLI & Testing (Kuliah 44–47)

Catatan belajar komprehensif untuk **File I/O & JSON (`serde`)**, **Membangun CLI Tool murni Rust**, **Automated Testing (`cargo test`)**, serta **Standar Kualitas Kode (`rustfmt`, `clippy`, `cargo doc`)** dalam ekosistem **CXB Parcels**.

---

## 1. File I/O & Serialisasi JSON dengan `serde` (Kuliah 44)

`serde` (*SERialize / DEserialize*) adalah fondasi pertukaran data di Rust. Dengan makro `#[derive(Serialize, Deserialize)]`, struct domain dapat langsung disimpan ke JSON, TOML, YAML, atau format biner tanpa boilerplate manual.

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParcelRecord {
    pub tracking_code: String,
    pub recipient_name: String,
    pub destination_city: String,
    pub weight_grams: u32,
    pub is_express: bool,
}
```

### Praktik Baik Operasi File
- Gunakan `std::fs::write` dan `std::fs::read_to_string` untuk file konfigurasi/manifest berukuran kecil hingga sedang.
- Gunakan `std::env::temp_dir()` disertai PID proses (`std::process::id()`) saat membuat file sementara di pengujian agar tes paralel tidak saling menimpa.
- Selalu bersihkan file sementara setelah selesai dipakai.

### Abstraksi `ManifestStore` untuk Penyimpanan yang Mudah Diuji (DIP & OCP)
Alih-alih memanggil `std::fs` secara langsung di dalam alur kerja bisnis, definisikan trait sempit `ManifestStore` (`save_manifest` dan `load_manifest`) sehingga layanan tingkat tinggi seperti `sync_and_verify_manifest(manifest_store: &dyn ManifestStore, ...)` hanya bergantung pada abstraksi:

| Adaptor Konkret | Peran | Manfaat |
| :--- | :--- | :--- |
| `FileManifestStore` | Menyimpan dan memuat manifest JSON di disk via `std::fs` | Digunakan pada eksekusi nyata dan uji integrasi file sementara |
| `InMemoryManifestStore` | Menyimpan payload JSON di memori via `RefCell<Option<String>>` | Menguji alur kerja manifest secara cepat, terisolasi, dan tanpa menyentuh disk |

Dengan pola **Dependency Inversion Principle (DIP)** ini, penambahan backend baru (misalnya basis data atau object storage) cukup menambahkan implementasi `ManifestStore` baru tanpa mengubah logika `sync_and_verify_manifest` (**Open/Closed Principle**).

---

## 2. Membangun CLI Tool yang Mudah Diuji (Kuliah 45)

Alih-alih membaca `std::env::args()` langsung di dalam logika bisnis, pisahkan fungsi parser agar menerima iterator `&str` (`IntoIterator<Item = &'input str>`).

| Pola Desain | Keunggulan |
| :--- | :--- |
| Memisahkan `parse_cli_arguments` dari `main()` | Dapat diuji 100% dengan unit test tanpa menjalankan binary eksternal |
| Representasi perintah dengan `enum DeskCommand` | Compiler memaksa penanganan semua sub-perintah secara menyeluruh (`exhaustive match`) |
| Error terstruktur (`CliParseError`) | Pesan bantuan/kesalahan jelas dan deterministik |

```text
cxb-desk register CXB-2026-001 Bandung 1500 --express
cxb-desk track CXB-2026-001
cxb-desk summary --city Bandung
```

---

## 3. Pengujian Otomatis dengan `cargo test` (Kuliah 46)

Rust menyediakan kerangka pengujian bawaan langsung di dalam bahasa tanpa pustaka eksternal tambahan.

| Atribut / Makro | Fungsi |
| :--- | :--- |
| `#[cfg(test)] mod tests` | Hanya dikompilasi saat menjalankan `cargo test`, tidak membebani binary rilis |
| `#[test]` | Menandai fungsi sebagai kasus uji |
| `#[should_panic(expected = "...")]` | Memverifikasi fungsi benar-benar panic dengan pesan tertentu |
| `assert_eq!` / `assert_ne!` / `assert!` | Memverifikasi ekspektasi nilai dan kondisi |

### Menjalankan Tes Spesifik
- `cargo test` — menjalankan seluruh unit test, integration test, dan doc test.
- `cargo test cli_parser` — hanya menjalankan tes yang namanya mengandung `cli_parser`.
- `cargo test -- --nocapture` — menampilkan output `println!` saat tes berjalan.

---

## 4. Standar Kualitas: `rustfmt`, `clippy`, dan `cargo doc` (Kuliah 47)

Ekosistem Cargo menyatukan alat kualitas kode dalam satu perintah standar:

| Perintah | Tujuan |
| :--- | :--- |
| `cargo fmt --check` | Memastikan gaya penulisan seragam sesuai konvensi komunitas Rust |
| `cargo clippy --all-targets -- -D warnings` | Mendeteksi bug halus, kode tidak idiomatik, dan alokasi tak perlu; gagal jika ada warning |
| `cargo doc --no-deps --open` | Menghasilkan dokumentasi HTML dari komentar `/** ... */` sekaligus menguji contoh kode |

---

## 5. Jebakan Umum (Common Pitfalls)

1. **Menggunakan `unwrap()` pada I/O produksi**: File bisa tidak ditemukan atau rusak; selalu kembalikan `Result` dengan tipe error yang jelas.
2. **Menulis file sementara ke direktori kerja proyek**: Dapat meninggalkan sampah di git workspace; gunakan `std::env::temp_dir()` dan hapus kembali.
3. **CLI yang memblokir `stdin` di `main()`**: Menyulitkan otomatisasi dan CI; rancang sub-perintah berbasis argumen atau reader yang dapat disimulasikan.
4. **Mengabaikan kasus batas (*boundary cases*) dalam tes**: Selalu uji berat `0`, batas tepat `1.000g`, `1.001g`, dan batas maksimum `50.000g`.
5. **Mengabaikan peringatan Clippy**: Peringatan Clippy sering mengungkap potensi *performance overhead* atau kesalahan logika sejak dini.
