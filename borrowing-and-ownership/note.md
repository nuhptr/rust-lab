# Modul 3: Ownership, Borrowing, dan String UTF-8 (Kuliah 13–20)

Catatan belajar komprehensif untuk **CXB Parcels** mengenai inti sistem memori Rust: perbedaan *Stack* dan *Heap*, *Ownership* & *Move Semantics*, `Copy` vs `Clone`, referensi *immutable* & *mutable*, *Drop* & *RAII*, serta `String`, `&str`, *slices*, dan teks UTF-8 multi-byte.

---

## 1. Memori Stack vs Heap (Kuliah 13)

Memahami lokasi data di memori adalah kunci memahami *ownership* di Rust:

| Aspek | *Stack* | *Heap* |
| --- | --- | --- |
| Ukuran data | Tetap dan diketahui saat kompilasi (`u32`, `bool`, `[u8; 4]`) | Dinamis / dapat berubah saat runtime (`String`, `Vec<T>`) |
| Kecepatan alokasi | Sangat cepat (hanya menggeser *stack pointer*, LIFO) | Lebih lambat (allocator mencari blok kosong & mengembalikan pointer) |
| Akses data | Sangat ramah *CPU cache* | Perlu mengikuti pointer (*pointer indirection*) |
| Pembersihan | Otomatis saat *stack frame* berakhir | Otomatis saat pemilik (*owner*) keluar dari *scope* (`Drop`) |

---

## 2. Tiga Aturan Emas Ownership & Move Semantics (Kuliah 14)

Setiap nilai di Rust mematuhi tiga aturan:

1. Setiap nilai memiliki tepat **satu pemilik (*owner*)**.
2. Hanya boleh ada **satu pemilik dalam satu waktu**.
3. Ketika pemilik keluar dari *scope*, nilai tersebut otomatis dibebaskan (*dropped*).

### Apa Itu *Move*?

Untuk tipe yang memiliki alokasi *heap* (seperti `String`), penugasan `let new_owner = original_owner;` **memindahkan kepemilikan (*move*)** bukan menyalin isi *heap*. Setelah dipindah, `original_owner` tidak lagi valid sehingga mencegah *double-free*.

```rust
let manifest_title = String::from("Manifest Jakarta");
let dispatched_title = manifest_title; // Kepemilikan berpindah (move)
// manifest_title tidak bisa dipakai lagi di sini (compile error E0382)
```

---

## 3. `Copy` vs `Clone` (Kuliah 15)

| Trait | Mekanisme | Biaya | Syarat |
| --- | --- | --- | --- |
| `Copy` | Salinan bit-per-bit implisit saat penugasan | Sangat murah (hanya *stack*) | Semua field harus `Copy`; tidak boleh mengimplementasikan `Drop` |
| `Clone` | Duplikasi eksplisit lewat `.clone()` | Bisa mahal (alokasi *heap* baru) | Dapat diterapkan ke hampir semua tipe, termasuk `String` & `Vec` |

Di **CXB Parcels**, dimensi fisik paket (`u32` panjang, lebar, tinggi) cocok menjadi `Copy`, sedangkan manifest berisi daftar alamat (`String`) hanya mengimplementasikan `Clone` agar duplikasi *heap* selalu terlihat eksplisit di kode.

---

## 4. Referensi *Immutable* (`&T`) & *Mutable* (`&mut T`) (Kuliah 16–17)

Alih-alih memindahkan kepemilikan (*move*) setiap kali memanggil fungsi, kita dapat **meminjam (*borrow*)** nilai melalui referensi.

### Aturan *Borrow Checker* (Aliasing XOR Mutability)

Pada satu titik waktu dalam suatu *scope*, untuk data yang sama kita hanya boleh memiliki salah satu dari:

- **Banyak referensi *immutable*** (`&T`) sekaligus (banyak pembaca, nol penulis), **ATAU**
- **Tepat satu referensi *mutable*** (`&mut T`) (satu penulis eksklusif, nol pembaca lain).

Aturan ini menghilangkan *data race* dan *iterator invalidation* sejak tahap kompilasi. Berkat **NLL (*Non-Lexical Lifetimes*)**, masa hidup sebuah referensi berakhir pada penggunaan terakhirnya—bukan di akhir blok `}`.

---

## 5. *Scope*, RAII, dan Trait `Drop` (Kuliah 18)

Rust menerapkan pola **RAII (*Resource Acquisition Is Initialization*)**. Ketika sebuah nilai keluar dari *scope*, Rust otomatis memanggil metode `Drop::drop(&mut self)` dalam urutan **terbalik (LIFO)** dari urutan pembuatannya.

- Sangat ideal untuk menutup berkas, melepas kunci gerbang gudang (*depot gate lock*), atau mengembalikan koneksi jaringan secara deterministik.
- Jika ingin membebaskan nilai lebih awal sebelum akhir blok, gunakan `std::mem::drop(nilai)` (bukan memanggil `.drop()` langsung).

---

## 6. `String`, `&str`, dan *Slices* (Kuliah 19)

| Tipe | Kepemilikan | Lokasi | Kapan Digunakan |
| --- | --- | --- | --- |
| `String` | Dimiliki (*owned*), dapat tumbuh | Pointer di *stack*, buffer UTF-8 di *heap* | Saat struct perlu menyimpan atau memodifikasi teks |
| `&str` | Dipinjam (*borrowed string slice*) | Pointer + panjang di *stack* | Parameter fungsi pembaca teks (terima `&String` via *Deref Coercion* maupun literal `"..."`) |
| `&[T]` | *Slice* koleksi generik | Pointer + panjang di *stack* | Parameter fungsi pembaca sebagian/seluruh `Vec<T>` atau array `[T; N]` |

---

## 7. Teks UTF-8 Multi-Byte (Kuliah 20)

Semua `String` dan `&str` di Rust **dijamin merupakan UTF-8 yang valid**. Karena satu karakter UTF-8 (*Unicode Scalar Value*) bisa memakan 1 sampai 4 byte (misalnya huruf ASCII = 1 byte, huruf beraksen = 2 byte, emoji paket `📦` = 4 byte):

- Rust **melarang indexing langsung** seperti `label[0]` karena dapat membelah karakter di tengah byte dan merusak UTF-8.
- `.len()` mengembalikan **jumlah byte**, sedangkan `.chars().count()` mengembalikan **jumlah karakter Unicode**.
- Untuk memotong teks secara aman tanpa *panic*, gunakan `.is_char_boundary(index)`, `.get(start..end)`, atau iterasi `.chars().take(count)`.

---

## 8. Jebakan Umum (*Common Pitfalls*)

1. **Menggunakan `&String` di parameter fungsi**: Selalu pilih `&str` agar fungsi fleksibel menerima `&String`, literal `&'static str`, maupun potongan *slice*.
2. **Melakukan *slicing* teks dengan indeks byte mentah (`&label[0..5]`)**: Jika indeks jatuh di tengah karakter emoji atau aksara non-ASCII, program akan *panic* saat runtime. Gunakan `.get(...)` atau `.chars()`.
3. **Menahan referensi `&T` sambil mencoba meminjam `&mut T`**: Pastikan semua pembacaan referensi *immutable* selesai sebelum membuat referensi *mutable*.
4. **Menganggap `.clone()` adalah solusi utama untuk *borrow checker***: Pahami dulu siapa pemilik data yang sebenarnya; gunakan `&T` jika hanya membaca, dan `.clone()` hanya bila salinan independen memang diperlukan.
5. **Mencoba memanggil `nilai.drop()` secara manual**: Kompiler menolak ini untuk mencegah *double drop*; gunakan `std::mem::drop(nilai)`.
