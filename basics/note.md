# Modul 1 & 2: Dasar Rust & Fondasi Sistem (Kuliah 01–12)

Catatan belajar komprehensif untuk **CXB Parcels** yang mencakup fondasi keamanan memori, alur kompilasi Rust, perangkat ekosistem (`rustup` & `cargo`), cara membaca pesan kesalahan kompiler, variabel, tipe numerik, alur kontrol, fungsi, makro, dan pembacaan input pengguna.

---

## 1. Mengapa Rust & Keamanan Memori (Kuliah 01–02)

Rust dirancang untuk menggabungkan **performa setara C/C++** (tanpa *garbage collector*) dengan **keamanan memori pada waktu kompilasi (*compile-time memory safety*)**. Dalam sistem logistik seperti **CXB Parcels**, satu *bug* memori seperti *use-after-free* atau *data race* dapat merusak data manifest pengiriman saat trafik puncak.

### Perbandingan Model Manajemen Memori

| Aspek | C / C++ | Java / Go / Python | Rust |
| --- | --- | --- | --- |
| Manajemen Memori | Manual (`malloc`/`free`) | *Garbage Collector* (GC) | *Ownership* & *Borrow Checker* |
| Risiko *Null Pointer* / *Dangling* | Tinggi | Rendah (*NullPointerException* / `nil`) | Dicegah saat kompilasi (`Option<T>`) |
| *Overhead* Runtime | Nol | Ada jeda GC (*GC pause*) | Nol (*Zero-cost abstractions*) |
| *Data Race* di *Concurrency* | Mungkin terjadi | Mungkin terjadi (deteksi runtime) | Dicegah saat kompilasi (`Send`/`Sync`) |

---

## 2. Alur Kerja Kompiler Rust (Kuliah 03)

Kode sumber `.rs` melewati beberapa tahapan sebelum menjadi berkas eksekusi (*binary*) mesin:

1. **Parsing -> AST (*Abstract Syntax Tree*)**: Memeriksa sintaks dasar dan membangun pohon sintaks.
2. **HIR (*High-Level Intermediate Representation*)**: Menyederhanakan sintaks (*desugaring* seperti `for` menjadi `loop` + iterator) dan melakukan *type inference*.
3. **MIR (*Mid-Level Intermediate Representation*)**: Tahap krusial tempat **Borrow Checker** memverifikasi *ownership*, *lifetime*, dan inisialisasi variabel.
4. **LLVM IR -> Machine Code**: Optimasi tingkat rendah dan generasi biner asli sesuai arsitektur target (misalnya `aarch64-apple-darwin` atau `x86_64-unknown-linux-gnu`).

---

## 3. Terminal, `rustup`, dan `cargo` (Kuliah 04–06)

- **`rustup`**: Manajer *toolchain* Rust. Mengatur versi `stable`, `beta`, `nightly`, komponen `clippy`, `rustfmt`, serta target kompilasi silang (*cross-compilation*).
- **`rustc`**: Kompiler Rust langsung (jarang dipanggil manual untuk proyek nyata).
- **`cargo`**: Manajer paket, *build system*, dan *test runner* resmi Rust.

### Perintah Cargo Sehari-hari

| Perintah | Kegunaan |
| --- | --- |
| `cargo new nama_proyek` | Membuat proyek biner baru lengkap dengan `Cargo.toml` |
| `cargo check` | Memeriksa tipe dan *borrow checker* tanpa menghasilkan biner (sangat cepat) |
| `cargo build --release` | Mengompilasi biner dengan optimasi penuh di `target/release/` |
| `cargo run -p basics` | Menjalankan crate tertentu di dalam Cargo workspace |
| `cargo test` | Menjalankan seluruh *unit test* dan *integration test* |
| `cargo clippy --all-targets -- -D warnings` | Analisis statis ketat untuk praktik terbaik Rust |
| `cargo fmt --check` | Memastikan format kode sesuai standar `rustfmt` |

---

## 4. Membaca Pesan Kesalahan Kompiler (Kuliah 07)

Kompiler `rustc` terkenal karena pesan kesalahannya yang diagnostik dan edukatif. Setiap pesan kesalahan umumnya memuat:

1. **Kode Kesalahan** (misalnya `E0384`, `E0382`, `E0308`) yang bisa dijelaskan lebih rinci lewat `rustc --explain E0384`.
2. **Lokasi Presisi**: Nama berkas, nomor baris, dan kolom yang menunjuk langsung ke sumber masalah.
3. **Saran Perbaikan (*Help / Suggestion*)**: Kompiler sering menyertakan kode perbaikan yang bisa langsung diterapkan.

---

## 5. Variabel, Mutabilitas, Konstanta, dan Shadowing (Kuliah 08)

Di Rust, semua variabel bersifat **immutable secara bawaan** (*immutable by default*) demi mencegah mutasi tak sengaja pada data operasional.

```rust
let parcel_code = "CXB-001"; // Immutable
let mut retry_count = 0_u32; // Mutable secara eksplisit
retry_count += 1;

const MAX_PARCEL_WEIGHT_GRAMS: u32 = 30_000; // Wajib anotasi tipe & nilai konstan saat kompilasi
```

### Perbedaan `mut` vs *Shadowing*

| Fitur | `let mut` | *Shadowing* (`let` ulang) |
| --- | --- | --- |
| Mengubah nilai | Ya, di alamat memori yang sama | Membuat *binding* baru dengan nama sama |
| Mengubah tipe data | **Tidak boleh** | **Boleh** (misalnya `&str` -> `u32`) |
| Mutabilitas setelahnya | Tetap `mut` | Bisa kembali *immutable* |

---

## 6. Tipe Data Lengkap: Scalar, Compound, Overflow, dan Konversi Aman (Kuliah 09)

Rust adalah bahasa *statically typed* yang membagi tipe data bawaan menjadi dua kategori utama: **Scalar** (satu nilai tunggal) dan **Compound** (gabungan beberapa nilai di stack).

### A. Tipe Skalar (*Scalar Types*)

| Kategori | Tipe | Ukuran | Catatan & Contoh Kasus CXB Parcels |
| --- | --- | --- | --- |
| Signed Integer | `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | 1–16 byte / arsitektur | Nilai bisa negatif, mis. suhu gudang *cold chain* (`-18_i8`) |
| Unsigned Integer | `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | 1–16 byte / arsitektur | Nilai non-negatif, mis. berat paket (`u32`), tarif (`u64`), indeks (`usize`) |
| Floating-Point | `f32`, `f64` (default) | 4 / 8 byte | Kalkulasi dimensi & berat volumetrik; **jangan** dipakai untuk uang |
| Boolean | `bool` | 1 byte | `true` / `false`, mis. `is_perishable`, `is_fragile` |
| Character | `char` | **4 byte** | *Unicode Scalar Value* (mendukung emoji `'📦'`, `'⚡'`), berbeda dari 1-byte `char` di C |
| Unit | `()` | **0 byte** | Nilai kosong yang dikembalikan fungsi tanpa nilai balik |

### B. Tipe Majemuk (*Compound Types*)

- **Tuple `(T, U, V)`**: Mengelompokkan beberapa nilai dengan tipe berbeda dan panjang tetap di stack. Diakses lewat *destructuring* (`let (length, width, height) = dimensions;`) atau indeks titik (`profile.0`).
- **Fixed-Size Array `[T; N]`**: Koleksi elemen bertipe sama dengan panjang tetap di stack (mis. `let zone_tariffs: [u32; 5] = [...]`). Gunakan `.get(index)` untuk akses aman tanpa risiko *panic* akibat indeks di luar batas.

### C. Konversi Tipe: `as` vs `From` / `TryFrom`

- **`From::from`** (mis. `u64::from(weight_u32)`): Konversi pelebaran yang dijamin 100% aman dan tanpa kehilangan data (*infallible*).
- **`TryFrom::try_from`** (mis. `u16::try_from(weight_u32)`): Mengembalikan `Result`, menolak nilai yang meluap alih-alih memotong bit secara diam-diam seperti casting `as`.

### D. Penanganan Integer Overflow

Pada mode *debug*, *integer overflow* akan memicu **panic**; pada mode *release*, secara bawaan terjadi *two's complement wrapping*. Untuk sistem finansial dan berat paket di **CXB Parcels**, gunakan metode aritmetika eksplisit:

| Metode | Perilaku saat Overflow | Contoh Kasus CXB Parcels |
| --- | --- | --- |
| `checked_add` / `checked_mul` | Mengembalikan `Option<T>` (`None` jika meluap) | Menghitung total biaya kirim atau akumulasi berat kargo |
| `saturating_add` / `saturating_sub` | Menahan nilai di batas `MAX` atau `MIN` (`0` untuk unsigned) | Mengurangi skor prioritas tanpa menjadi negatif |
| `wrapping_add` | Melingkar kembali dari batas bawah (*wrap around*) | Nomor urut siklik (*sequence counter*) pada pemindai |
| `overflowing_add` | Mengembalikan tuple `(hasil, bool_overflow)` | Audit kalkulasi yang butuh bendera deteksi luapan |

---

## 7. Alur Kontrol: `if`, `match`, `loop`, `while`, `for` (Kuliah 10)

- **`if` adalah ekspresi**: Dapat mengembalikan nilai langsung ke dalam `let` selama semua cabang menghasilkan tipe yang sama.
- **`match` bersifat *exhaustive***: Kompiler memaksa setiap kemungkinan nilai ditangani, sehingga tidak ada zona pengiriman atau status paket yang terlewat.
- **`loop` dapat mengembalikan nilai**: Menggunakan `break nilai;` untuk keluar dari perulangan sambil mengembalikan hasil.
- **`while`**: Mengulang selama kondisi bernilai `true`.
- **`for`**: Cara paling aman dan idiomatik untuk mengiterasi rentang (`1..=5`) atau koleksi tanpa risiko *index out of bounds*.

---

## 8. Fungsi, Ekspresi vs Pernyataan, Makro, dan Input Pengguna (Kuliah 11–12)

### Pernyataan (*Statement*) vs Ekspresi (*Expression*)

- **Statement**: Melakukan aksi dan tidak mengembalikan nilai (diakhiri titik koma `;`), contohnya `let weight = 500;`.
- **Expression**: Mengevaluasi dan menghasilkan nilai (tanpa `;` di baris terakhir blok), contohnya `weight * 2`.

### Fungsi vs Makro

- **Fungsi** (`fn calculate_fee(...)`): Jumlah dan tipe parameter tetap, dipanggil saat runtime.
- **Makro** (`println!`, `format!`, `vec!`, `macro_rules!`): Ditandai tanda seru `!`, diekspansi menjadi kode Rust pada saat kompilasi, dan dapat menerima jumlah argumen bervariasi (*variadic*).

### Membaca Input Pengguna Secara Aman & Teruji

Daripada mengikat fungsi langsung ke `std::io::stdin()`, terapkan pola menerima trait `std::io::BufRead`. Dengan cara ini:

1. Pada produksi, kita meneruskan `std::io::stdin().lock()`.
2. Pada pengujian (*unit test*) dan demo otomatis, kita meneruskan `std::io::Cursor::new("...")` sehingga program tidak pernah macet menunggu ketikan manual.

---

## 9. Jebakan Umum (*Common Pitfalls*)

1. **Menambahkan titik koma `;` pada baris nilai balik fungsi**: Mengubah ekspresi menjadi *statement* bertipe `()`, sehingga memicu error ketidakcocokan tipe (`expected u64, found ()`).
2. **Menggunakan `f64` untuk uang (Rupiah / Sen)**: Angka pecahan biner dapat menghasilkan galat presisi (`0.1 + 0.2 != 0.3`). Simpan biaya pengiriman dalam integer satuan terkecil (`u64` Rupiah atau sen).
3. **Mengabaikan *integer overflow* saat kalkulasi berat/tarif**: Gunakan `checked_add` atau `checked_mul` untuk memvalidasi kapasitas kontainer.
4. **Lupa memanggil `.trim()` sebelum `.parse()` pada input baris**: Input dari terminal selalu menyertakan karakter baris baru (`\n` atau `\r\n`) yang membuat `.parse::<u32>()` gagal.
5. **Mengandalkan mutasi variabel padahal *shadowing* lebih aman**: Jika variabel hanya perlu dikonversi dari teks ke angka lalu tidak diubah lagi, *shadowing* menjaga variabel tetap *immutable*.
