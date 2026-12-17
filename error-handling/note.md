# Modul 5: Error Handling di Rust (Kuliah 25–28)

Modul ini membahas pendekatan Rust dalam menangani ketiadaan nilai (*absence of value*) dan kegagalan operasi (*recoverable & unrecoverable errors*) pada sistem logistik **CXB Parcels** tanpa menggunakan `null` atau *exception* bergaya Java/Python.

---

## 1. `Option<T>` vs `null` (Kuliah 25)

Di banyak bahasa pemrograman, `null` atau `nil` menjadi sumber bug *NullPointerException* karena tipe data tidak memaksa pemanggil untuk memeriksa apakah nilai benar-benar ada. Rust **tidak memiliki `null`**. Sebagai gantinya, Rust menyediakan enum standar `Option<T>`:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

### Mengapa `Option<T>` Lebih Aman?
- **Eksplisit di level tipe**: `Option<String>` berbeda tipe dengan `String`. Anda tidak bisa langsung memakai nilai di dalam `Option<T>` sebelum membukanya (*unwrap* atau *pattern match*).
- **Kombinator fungsional**: Alih-alih menulis `match` bertingkat yang panjang, Rust menyediakan metode kombinator yang ringkas dan bebas risiko *panic*:

| Kombinator | Kegunaan | Contoh di CXB Parcels |
| :--- | :--- | :--- |
| `map(closure)` | Mengubah nilai `Some(nilai)` menjadi `Some(hasil_baru)`; jika `None` tetap `None` | Mengubah kode loker menjadi huruf kapital |
| `and_then(closure)` | Merangkai operasi yang juga mengembalikan `Option` (*flatMap*) | Mencari paket -> mengambil slot loker -> mengekstrak zona loker |
| `unwrap_or_else(closure)` | Menyediakan nilai cadangan secara *lazy* (hanya dieksekusi jika `None`) | Mengembalikan `"MEJA-LAYANAN-DEPOT"` jika paket tidak masuk loker |
| `unwrap_or(default)` | Menyediakan nilai cadangan secara *eager* (langsung dievaluasi) | Nilai konstanta sederhana seperti `0` |

```rust
let locker_zone = find_parcel_by_tracking(&manifest, "CXB-101")
    .and_then(|parcel| parcel.locker_slot.as_deref())
    .and_then(extract_locker_zone)
    .map(|zone| format!("Zona Loker {zone}"))
    .unwrap_or_else(|| String::from("Ambil di Meja Layanan Depot"));
```

---

## 2. `Result<T, E>` vs `panic!` (Kuliah 26)

Rust membedakan dua kategori kegagalan secara tegas:

| Aspek | Recoverable Error (`Result<T, E>`) | Unrecoverable Error (`panic!`) |
| :--- | :--- | :--- |
| **Kapan digunakan** | Input pengguna salah, berkas tidak ditemukan, berat paket melebihi batas, jaringan terputus | Bug pemrogram, invarian internal rusak, konfigurasi kritis tidak valid saat startup |
| **Efek eksekusi** | Mengembalikan `Err(kesalahan)` ke pemanggil untuk ditangani | Menghentikan thread (*unwinding* atau *abort*) |
| **Contoh di CXB Parcels** | Format berat `"dua-kilo"` gagal diparsing | Kebijakan kapasitas depot diinisialisasi dengan batas `0` gram |

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

> **Aturan Emas:** Di kode produksi (*library* maupun *backend service*), hindari `.unwrap()` dan `.expect()` pada data eksternal. Gunakan `Result<T, E>` agar pemanggil dapat memutuskan cara pemulihan (*retry*, *fallback*, atau mengembalikan respons HTTP 400).

---

## 3. Propagasi Error dengan Operator `?` (Kuliah 27)

Saat satu fungsi memanggil beberapa operasi yang masing-masing mengembalikan `Result`, menulis `match` berulang kali membuat kode sulit dibaca. Operator `?` menyederhanakan propagasi error:

- Jika hasil adalah `Ok(nilai)`, operator `?` mengekstrak `nilai` dan melanjutkan eksekusi.
- Jika hasil adalah `Err(kesalahan)`, operator `?` langsung mengembalikan `Err(From::from(kesalahan))` dari fungsi saat ini.

```rust
pub fn calculate_shipping_tariff(
    raw_weight: &str,
    max_allowed_grams: u32,
) -> Result<u32, String> {
    let parsed_weight = parse_weight_grams(raw_weight)?;
    let validated_weight = validate_parcel_weight(parsed_weight, max_allowed_grams)?;
    let tariff_rupiah = 12_000 + (validated_weight.div_ceil(1_000) * 5_000);

    Ok(tariff_rupiah)
}
```

Operator `?` juga dapat dipakai pada fungsi yang mengembalikan `Option<T>` untuk meneruskan `None` secara otomatis.

---

## 4. Custom Error Types: `Display`, `Error`, dan `From` (Kuliah 28)

Menggunakan `Result<T, String>` cocok untuk prototipe cepat, tetapi menyulitkan pemanggil yang ingin membedakan jenis kegagalan secara terstruktur (misalnya membedakan error validasi dengan error parsing angka).

Solusi idiomatis di Rust adalah membuat enum error kustom seperti `DepotError` dan mengimplementasikan tiga trait utama:

1. **`std::fmt::Display`**: Menyediakan pesan error yang ramah dibaca manusia/operator depot.
2. **`std::error::Error`**: Menandai tipe sebagai error standar Rust, serta menyediakan metode `source()` untuk melacak akar penyebab (*error chaining*).
3. **`From<SourceError>`**: Memungkinkan operator `?` mengonversi error pihak ketiga (seperti `std::num::ParseIntError`) secara otomatis menjadi varian `DepotError`.

```rust
impl From<ParseIntError> for DepotError {
    fn from(parse_error: ParseIntError) -> Self {
        Self::InvalidWeightFormat(parse_error)
    }
}
```

Dengan implementasi `From` tersebut, baris `let weight_grams: u32 = raw_weight_grams.trim().parse()?;` otomatis membungkus `ParseIntError` menjadi `DepotError::InvalidWeightFormat`.

---

## 5. Jebakan Umum (Common Pitfalls)

1. **Menggunakan `.unwrap()` di kode produksi**: Satu input tak terduga dari pelanggan dapat menjatuhkan seluruh proses server. Selalu tangani `Option`/`Result` dengan `match`, `if let`, kombinator, atau `?`.
2. **Memakai `unwrap_or(fungsi_mahal())` alih-alih `unwrap_or_else(|| fungsi_mahal())`**: Argumen `unwrap_or` **selalu dievaluasi** meskipun nilainya `Some`, sehingga bisa memicu alokasi `String` atau komputasi yang sia-sia.
3. **Mencampur tipe error dengan `?` tanpa implementasi `From`**: Operator `?` membutuhkan konversi `From<ErrorSumber>` ke tipe error fungsi tujuan. Tanpa itu, kompiler akan menolak kode.
4. **Lupa mengimplementasikan `Error::source()`**: Ketika membungkus error lain di dalam enum kustom, mengembalikan `Some(penyebab)` pada metode `source()` membantu sistem observabilitas dan *logging* menampilkan rantai penyebab lengkap.
