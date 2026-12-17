# Modul 4: Custom Types — Struct, Enum, Pattern Matching & Tipe Validasi Mandiri (Kuliah 21–24)

Catatan belajar komprehensif untuk **CXB Parcels** tentang pemodelan domain yang presisi di Rust: `struct` dan blok `impl`, atribut `#[derive(...)]`, `enum` berdata (*Algebraic Data Types*), `match` / `if let` / `let else`, serta pola *Newtype* untuk membuat keadaan tidak valid menjadi mustahil direpresentasikan (*Make Illegal States Unrepresentable*).

---

## 1. `struct`, Blok `impl`, dan `#[derive(...)]` (Kuliah 21)

`struct` mengelompokkan data terkait ke dalam satu tipe domain yang bermakna. Di Rust, data (`struct`) dipisahkan dari perilakunya (`impl`).

### Jenis Metode di Blok `impl`

| Bentuk | Penerima (*Receiver*) | Kegunaan di CXB Parcels |
| --- | --- | --- |
| *Associated Function* (konstruktor) | Tidak ada `self` (`Parcel::new(...)`) | Membuat instans `Parcel` baru dengan nilai awal terstruktur |
| Metode pembaca | `&self` | Menghitung tarif atau memeriksa apakah paket *fragile* tanpa mutasi |
| Metode mutator | `&mut self` | Memperbarui berat aktual atau mengganti kota tujuan |
| Metode pengonsumsi | `self` | Mengubah `Parcel` menjadi arsip akhir (*builder* / transisi status) |

### Trait Bawaan Populer lewat `#[derive(...)]`

- `Debug`: Memungkinkan pencetakan diagnostik `{:?}` dan `{:#?}`.
- `Clone`: Memungkinkan penyalinan eksplisit `.clone()`.
- `PartialEq` / `Eq`: Memungkinkan perbandingan kesetaraan `==` dan `!=` (penting untuk `assert_eq!` di *unit test*).

---

## 2. `enum` Berdata (*Tagged Unions*) (Kuliah 22)

Tidak seperti `enum` di C atau Java klasik yang hanya berupa daftar konstanta angka, `enum` di Rust adalah **Sum Type** yang setiap variannya dapat membawa struktur data berbeda:

```rust
pub enum DeliveryStatus {
    Registered { depot_code: String },
    InTransit { current_hub: String, estimated_hours: u16 },
    Delivered { recipient_name: String, signed_at_epoch: u64 },
}
```

Keuntungan utama bagi **CXB Parcels**: data seperti `recipient_name` dan `signed_at_epoch` **hanya ada** ketika status benar-benar `Delivered`. Kita tidak perlu lagi memiliki field opsional berserakan di satu `struct` besar yang rawan tidak konsisten.

---

## 3. Pencocokan Pola: `match`, `if let`, dan `let else` (Kuliah 23)

| Konstruksi | Kapan Digunakan | Kelebihan |
| --- | --- | --- |
| `match` | Menangani semua varian `enum` secara menyeluruh | *Exhaustive*: kompiler memberi error jika ada varian baru belum ditangani |
| `if let` | Hanya peduli pada **satu** pola tertentu dan mengabaikan sisanya | Jauh lebih ringkas daripada `match` dengan cabang `_ => {}` |
| `let ... else` | Mengekstrak nilai di jalur utama (*happy path*) dan langsung keluar (`return`/`break`) bila gagal | Mengurangi indentasi bersarang (*nested pyramid of doom*) |

---

## 4. Tipe Domain Validasi Mandiri / Pola *Newtype* (Kuliah 24)

Salah satu teknik terkuat di Rust adalah **Parse, Don't Validate** menggunakan *Newtype* (`struct TrackingNumber(String);`) dengan field internal **privat**:

1. Satu-satunya cara membuat `TrackingNumber` adalah melalui konstruktor `TrackingNumber::parse(...) -> Result<Self, String>`.
2. Karena field privat tidak dapat diubah langsung dari luar modul, setiap fungsi yang menerima `TrackingNumber` atau `ParcelWeightGrams` **dijamin saat kompilasi** bahwa datanya sudah valid—tanpa perlu validasi berulang di setiap lapisan layanan.
3. Karena *newtype* berfield tunggal memiliki representasi memori identik dengan tipe dalamnya, abstraksi ini **nol biaya (*zero-cost*)** saat runtime.

---

## 5. Jebakan Umum (*Common Pitfalls*)

1. **Membuat field *newtype* bersifat `pub`**: Jika menulis `pub struct ParcelWeightGrams(pub u32);`, kode luar bisa membuat `ParcelWeightGrams(0)` secara langsung dan membobol invarian validasi! Selalu biarkan field dalam privat dan sediakan konstruktor tervalidasi serta getter.
2. **Menulis cabang *wildcard* `_ => ...` terlalu dini pada `match` domain**: Jika kelak kita menambah varian baru seperti `DeliveryStatus::ReturnedToSender`, cabang `_` akan menyembunyikan varian baru tersebut dari pemeriksaan kompiler.
3. **Menyimpan status pengiriman sebagai `String` mentah (`"in_transit"` vs `"IN_TRANSIT"`)**: Kesalahan ketik (*typo*) baru ketahuan saat runtime. Selalu gunakan `enum`.
4. **Menggunakan `unwrap()` pada `if let` atau konstruktor validasi di kode produksi**: Propagasikan kesalahan dengan `Result` atau gunakan `let ... else` agar aplikasi tidak *panic*.
