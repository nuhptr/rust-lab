# Modul 6: Koleksi & Pemrograman Fungsional di Rust (Kuliah 29–33)

Modul ini membahas koleksi dinamis di *heap* (`Vec<T>`, `HashMap<K, V>`) serta fitur pemrograman fungsional Rust (*closures* dan *iterators*) yang memadukan keterbacaan tingkat tinggi dengan performa *zero-cost abstraction* pada sistem **CXB Parcels**.

---

## 1. `Vec<T>` — Daftar Dinamis di Heap (Kuliah 29)

`Vec<T>` menyimpan elemen bertipe sama secara berurutan di memori *heap* dan dapat bertumbuh secara dinamis.

- **Membuat vector**: `vec![a, b, c]` atau `Vec::with_capacity(kapasitas)` untuk mengurangi realokasi saat jumlah elemen sudah diperkirakan.
- **Akses aman vs indexing**:
  - `manifest[0]` memicu `panic!` jika indeks di luar batas.
  - `manifest.get(0)` mengembalikan `Option<&ManifestEntry>`, jauh lebih aman untuk input dinamis.
- **Aturan Borrow Checker pada `Vec`**: Anda tidak dapat memodifikasi (`push`) sebuah `Vec` selama masih ada referensi aktif ke elemen di dalamnya, karena realokasi dapat memindahkan seluruh isi `Vec` ke alamat memori baru.

---

## 2. `HashMap<K, V>` & `Entry` API (Kuliah 30)

`HashMap<K, V>` memetakan kunci unik ke nilai menggunakan tabel hash (rata-rata akses $O(1)$).

### Mengapa Menggunakan `Entry` API?
Pendekatan naif dengan `contains_key` lalu `insert` atau `get_mut` melakukan *hashing* dan pencarian dua kali. `Entry` API melakukan **satu kali lookup** saja:

```rust
let mut hub_counts: HashMap<String, usize> = HashMap::new();

for parcel in manifest {
    let parcel_count = hub_counts.entry(parcel.hub_code.clone()).or_insert(0);
    *parcel_count += 1;
}
```

Anda juga bisa menggabungkan `.and_modify(...)` dan `.or_insert(...)` untuk memperbarui agregat seperti total berat per hub.

---

## 3. Closures: `Fn`, `FnMut`, dan `FnOnce` (Kuliah 31)

*Closure* adalah fungsi anonim yang dapat menangkap (*capture*) variabel dari lingkungan sekitarnya. Rust secara otomatis mengimplementasikan trait yang paling sesuai berdasarkan cara *closure* menggunakan variabel yang ditangkap:

| Trait | Cara Menangkap Lingkungan | Jumlah Pemanggilan | Contoh Kasus CXB Parcels |
| :--- | :--- | :--- | :--- |
| `Fn` | Referensi tak berubah (`&T`) | Berkali-kali | Menghitung pajak pengiriman berdasarkan tarif tetap |
| `FnMut` | Referensi bisa diubah (`&mut T`) | Berkali-kali (butuh `mut`) | Mengurangi kuota voucher diskon setiap kali paket diproses |
| `FnOnce` | Mengambil kepemilikan (*move* `T`) | Maksimal 1 kali | Mengonsumsi tanda tangan operator untuk menyegel voucher sekali pakai |

> Hierarki trait: setiap `Fn` otomatis mengimplementasikan `FnMut` dan `FnOnce`; setiap `FnMut` otomatis mengimplementasikan `FnOnce`.

---

## 4. Trait `Iterator` & Iterator Kustom (Kuliah 32)

Semua koleksi di Rust dapat diiterasi melalui trait standar `Iterator`:

```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

Cukup dengan mengimplementasikan satu metode `next(&mut self)`, tipe kustom (seperti `TrackingBatchGenerator`) langsung mewarisi puluhan metode adaptor dan konsumen secara gratis (`take`, `filter`, `map`, `collect`, dll.).

---

## 5. Pipeline Iterator & *Zero-Cost Abstraction* (Kuliah 33)

Iterator di Rust bersifat **lazy**: adaptor seperti `.filter()` dan `.map()` tidak mengeksekusi apa pun sampai dipicu oleh metode konsumen (*consumer*) seperti `.collect()`, `.fold()`, `.sum()`, atau `.partition()`.

| Metode | Kategori | Kegunaan di CXB Parcels |
| :--- | :--- | :--- |
| `filter` | Adaptor (*lazy*) | Menyaring hanya pengiriman layanan kilat (*express*) |
| `map` | Adaptor (*lazy*) | Mengubah struct paket menjadi tarif atau label cetak |
| `enumerate` | Adaptor (*lazy*) | Memberi nomor urut pada daftar pengiriman kurir |
| `fold` | Konsumen (*eager*) | Mengakumulasi total pendapatan pengiriman dengan nilai awal eksplisit |
| `partition` | Konsumen (*eager*) | Memisahkan paket reguler dan paket berat dalam satu lintasan |

Kompiler LLVM mengoptimalkan rantai iterator ini menjadi kode mesin yang setara cepatnya dengan perulangan `for` manual—inilah prinsip **Zero-Cost Abstraction**.

---

## 6. Jebakan Umum (Common Pitfalls)

1. **Iterator adaptor tanpa konsumen**: Menulis `shipments.iter().map(|item| ...);` tidak melakukan apa-apa dan akan memicu peringatan kompiler (`unused Map that must be used`).
2. **Urutan `HashMap` tidak deterministik**: `HashMap` menggunakan *random hash state* (SipHash) untuk keamanan dari serangan DoS. Jangan mengandalkan urutan iterasi `HashMap`; urutkan kunci terlebih dahulu jika membutuhkan output yang konsisten.
3. **Salah memilih `.iter()`, `.iter_mut()`, atau `.into_iter()`**:
   - `.iter()` meminjam elemen (`&T`) — koleksi tetap bisa dipakai lagi.
   - `.iter_mut()` meminjam elemen secara mutable (`&mut T`).
   - `.into_iter()` memindahkan kepemilikan (`T`) — koleksi habis dikonsumsi.
4. **Menangkap variabel secara tidak sengaja dengan `move`**: Kata kunci `move` memindahkan seluruh variabel yang direferensikan ke dalam closure, sehingga variabel bertipe non-`Copy` seperti `String` tidak dapat dipakai lagi di luar closure.
