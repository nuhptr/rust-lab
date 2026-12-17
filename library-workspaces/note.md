# Modul 7: Modul, Privasi, Library Crate & Cargo Workspaces (Kuliah 34–36)

Modul ini membahas bagaimana proyek Rust berskala produksi diorganisasi menjadi modul yang rapi, batas privasi yang ketat, pemisahan antara *library crate* dan *binary crate*, serta manajemen banyak paket dalam satu **Cargo Workspace** pada ekosistem **CXB Parcels**.

---

## 1. Sistem Modul & Tingkat Visibilitas (Kuliah 34)

Di Rust, **semua item bersifat privat secara default** (*private by default*), termasuk struct, field struct, fungsi, dan modul turunan. Visibilitas dibuka secara sadar menggunakan modifier berikut:

| Modifier | Siapa yang Boleh Mengakses? | Contoh Kasus di CXB Parcels |
| :--- | :--- | :--- |
| *(default / privat)* | Hanya modul saat ini dan modul turunannya | Field internal `ParcelOrder` agar invarian berat & resi tidak dirusak |
| `pub(super)` | Hanya modul induk langsung (*parent module*) | Helper sanitasi resi di submodul `domain::validation` |
| `pub(crate)` | Seluruh modul di dalam crate yang sama, tidak terekspos keluar | Skor prioritas internal & fungsi kalkulasi rute internal di `routing` |
| `pub` | Publik bagi seluruh pemanggil eksternal (jika jalur modulnya juga publik atau di-re-export) | API publik `plan_shipment_route`, `ParcelOrder`, `RegionHub` |

### Pola *Facade* dengan `pub use`
Pengguna library tidak perlu tahu struktur file internal seperti `library_workspaces::routing::plan_shipment_route`. Dengan `pub use` di `src/lib.rs`, kita mengekspos permukaan API yang ringkas dan stabil:

```rust
mod domain;
mod routing;

pub use domain::{DispatchPlan, ParcelOrder, RegionHub};
pub use routing::{
    ExpressRoutePolicy, RoutePolicy, RouteTier, SameDayRoutePolicy, StandardRoutePolicy,
    plan_shipment_route,
};
```

Keuntungannya: kita bebas merestrukturisasi file internal `domain.rs` atau `routing.rs` tanpa mematahkan kode pemanggil eksternal.

---

## 2. Library Crate vs Binary Crate (Kuliah 35)

Satu paket Cargo (`Cargo.toml`) dapat memiliki **paling banyak satu *library crate*** (`src/lib.rs`) dan **satu atau lebih *binary crate*** (`src/main.rs` atau `src/bin/*.rs`):

| Aspek | Library Crate (`src/lib.rs`) | Binary Crate (`src/main.rs`) |
| :--- | :--- | :--- |
| **Peran** | Menyimpan logika bisnis & domain yang dapat dipakai ulang dan diuji | Titik masuk eksekusi (`fn main()`) — CLI, server, atau worker |
| **Cara konsumsi** | Diimpor melalui nama crate (`use library_workspaces::...`) | Dijalankan dengan `cargo run -p library-workspaces` |
| **Aturan penting** | Pemilik deklarasi `mod domain; mod routing;` | **Jangan** mendeklarasikan ulang `mod domain;` di `main.rs`; impor langsung dari library crate |

> **Pola Thin Binary + Fat Library**: Tempatkan seluruh logika bisnis di `src/lib.rs` agar dapat diuji melalui *integration tests* (`tests/`) maupun dipakai ulang oleh crate lain di workspace.

### Ekstensibilitas Library dengan Trait `RoutePolicy` (OCP & DIP)
Agar API publik library tetap stabil saat kebutuhan bisnis bertambah, fungsi inti seperti `plan_shipment_route` dan `dispatch_batch_orders` bergantung pada abstraksi trait `&dyn RoutePolicy` (**Dependency Inversion Principle / DIP**), bukan pada tipe enum konkret. Dengan pola ini, penambahan layanan baru seperti `SameDayRoutePolicy` atau kebijakan promo khusus dari crate pemanggil dapat dilakukan tanpa memodifikasi kode perencana inti (**Open/Closed Principle / OCP**).

---

## 3. Cargo Workspaces & Memilih Crate dari `crates.io` (Kuliah 36)

### Cargo Workspaces
Saat sistem berkembang (misalnya memisahkan `cxb-domain`, `cxb-routing`, `cxb-cli`, dan `cxb-api`), **Cargo Workspace** menyatukan beberapa crate dalam satu repositori dengan:
- Satu `Cargo.toml` root yang mendefinisikan `[workspace] members = [...]` dan `[workspace.package]`.
- Satu berkas `Cargo.lock` bersama agar versi dependensi konsisten di semua crate.
- Satu direktori `target/` bersama agar proses kompilasi ulang jauh lebih cepat.

Repositori `rust-lab` ini sendiri adalah contoh nyata **Cargo Workspace** di mana setiap modul mewarisi `version.workspace = true`, `edition.workspace = true`, `authors.workspace = true`, dan `license.workspace = true`.

### Checklist Memilih Crate dari `crates.io`
Rust sengaja menjaga *standard library* (`std`) tetap ramping. Saat memilih dependensi eksternal dari `crates.io`, evaluasi hal berikut:
1. **Aktivitas & Pemeliharaan**: Periksa rilis terbaru, isu terbuka, dan dukungan edisi Rust terbaru.
2. **Adopsi & Ekosistem**: Crate standar industri seperti `serde` (serialisasi), `tokio` (async runtime), `thiserror`/`anyhow` (error handling), `clap` (CLI), dan `tracing` (observabilitas).
3. **Lisensi & Keamanan**: Pastikan lisensi kompatibel (`MIT`/`Apache-2.0`) dan periksa audit keamanan (`cargo audit`).
4. **Minimalis terhadap dependensi**: Hindari menarik puluhan sub-dependensi berat hanya untuk utilitas kecil yang mudah ditulis sendiri dengan `std`.

---

## 4. Jebakan Umum (Common Pitfalls)

1. **Mendeklarasikan `mod foo;` di `lib.rs` DAN `main.rs` sekaligus**: Kompiler akan mengompilasi `foo.rs` dua kali menjadi dua tipe berbeda yang tidak kompatibel, sekaligus memicu peringatan `dead_code`.
2. **Membuat semua field struct `pub` secara sembarangan**: Membuka semua field memudahkan kode luar membuat objek dalam kondisi tidak valid (misalnya paket dengan berat `0` gram atau resi kosong). Pertahankan field privat dan sediakan konstruktor tervalidasi.
3. **Lupa mengganti tanda hubung (`-`) menjadi garis bawah (`_`) saat impor**: Nama paket di `Cargo.toml` adalah `library-workspaces`, tetapi di kode Rust diimpor sebagai `use library_workspaces::...;`.
4. **Menambahkan dependensi tanpa mengaktifkan fitur minimal**: Gunakan `default-features = false` dan aktifkan hanya *feature flags* yang dibutuhkan agar waktu kompilasi dan ukuran biner tetap kecil.
