# Modul 8: Lifetimes & Traits (Kuliah 37–43)

Catatan belajar komprehensif untuk memahami **Generics**, **Traits**, **Standard Traits**, **Smart Conversions (`Deref`, `AsRef`, `Cow`)**, **Trait Objects (`dyn`)**, **Lifetimes**, dan **Zero-Copy Parsing** dalam ekosistem **CXB Parcels**.

---

## 1. Generics & Monomorphization (Kuliah 37)

**Generics** memungkinkan kita menulis struktur data dan fungsi yang dapat bekerja pada berbagai tipe tanpa duplikasi kode dan **tanpa biaya performa di runtime**.

Rust menerapkan **monomorphization** saat kompilasi: compiler menghasilkan salinan kode mesin yang spesifik untuk setiap tipe konkret yang digunakan.

```rust
pub struct BatchContainer<Item> {
    batch_code: String,
    items: Vec<Item>,
}
```

| Aspek | Generics (`<Item>`) | Duplikasi Manual |
| :--- | :--- | :--- |
| Ukuran biner | Sedikit bertambah per tipe konkret | Sama dengan generics |
| Performa runtime | **Zero-cost** (static dispatch) | Zero-cost |
| Maintainability | Sangat tinggi (satu sumber kebenaran) | Rendah (rawan tidak sinkron) |

---

## 2. Traits & Trait Bounds (Kuliah 38)

**Trait** mendefinisikan perilaku bersama (*shared behavior*), mirip dengan *interface* di bahasa lain, tetapi mendukung **default method** dan **trait bounds** yang ketat saat kompilasi.

```rust
pub trait Shippable {
    fn tracking_code(&self) -> &str;
    fn weight_grams(&self) -> u32;
    fn shipping_cost_rupiah(&self) -> u64;

    fn shipping_summary(&self) -> String {
        format!(
            "[{}] {}g -> Rp{}",
            self.tracking_code(),
            self.weight_grams(),
            self.shipping_cost_rupiah()
        )
    }
}
```

### Cara Menulis Trait Bounds

1. **Sintaks `impl Trait`** (ringkas untuk parameter tunggal):
   `fn print_label(parcel: &impl Shippable)`
2. **Sintaks generic bound**:
   `fn print_label<Item: Shippable>(parcel: &Item)`
3. **Klausa `where`** (paling rapi untuk banyak bound):
   ```rust
   impl<Item> BatchContainer<Item>
   where
       Item: Shippable,
   {
       pub fn total_shipping_cost_rupiah(&self) -> u64 { ... }
   }
   ```

---

## 3. Standard Traits: `Display`, `From`, `Default`, `Ord` (Kuliah 39)

Rust menyediakan sekumpulan trait standar agar tipe buatan kita terasa idiomatik dan kompatibel dengan pustaka standar:

| Trait | Kegunaan Utama | Catatan Penting |
| :--- | :--- | :--- |
| `Display` | Format ramah manusia (`println!("{parcel}")`) | Tidak bisa di-`derive`, harus diimplementasikan manual |
| `From<Source>` | Konversi tanpa gagal (*infallible*) | Otomatis memberikan implementasi `Into<Target>` |
| `Default` | Nilai bawaan yang valid | Bisa `derive` atau manual jika ada nilai bisnis spesifik |
| `PartialOrd` / `Ord` | Pengurutan deterministik (`Vec::sort`, `BTreeMap`) | Konsisten dengan `PartialEq` dan `Eq` |

---

## 4. Smart Conversions: `Deref`, `AsRef`, dan `Cow` (Kuliah 40)

### `Deref` & Deref Coercion
Implementasi `Deref<Target = str>` pada *newtype* seperti `TrackingCode(String)` memungkinkan `&TrackingCode` otomatis dikonversi (*coerced*) menjadi `&str` saat dipanggil ke fungsi yang menerima `&str`.

### `AsRef<Target>`
Digunakan pada parameter fungsi agar pemanggil dapat mengirim `&str`, `String`, maupun *newtype* yang mengimplementasikan `AsRef<str>` secara fleksibel tanpa `.as_str()` manual.

### `Cow<'label, str>` (*Clone-on-Write*)
`Cow` adalah enum dengan dua varian:
- `Cow::Borrowed(&'label str)`: **nol alokasi heap** jika data tidak perlu diubah.
- `Cow::Owned(String)`: hanya mengalokasikan `String` baru ketika transformasi benar-benar dibutuhkan.

---

## 5. Trait Objects & Dynamic Dispatch (`dyn`) (Kuliah 41)

Ketika kita perlu menyimpan berbagai tipe berbeda dalam satu koleksi (misalnya `SmsNotifier` dan `WebhookNotifier` dalam satu `Vec`), kita menggunakan **trait object** seperti `Box<dyn CourierNotifier>`.

| Kriteria | Static Dispatch (`impl Trait` / `<Item: Trait>`) | Dynamic Dispatch (`&dyn Trait` / `Box<dyn Trait>`) |
| :--- | :--- | :--- |
| Resolusi metode | Compile-time (monomorphization) | Runtime melalui *vtable* |
| Koleksi heterogen | Tidak bisa langsung dalam satu `Vec` | **Bisa** (`Vec<Box<dyn Trait>>`) |
| Inlining compiler | Sangat agresif | Terbatas karena pointer tidak langsung |
| Syarat *dyn-compatible* | Tidak ada batasan khusus | Metode tidak boleh generic atau mengembalikan `Self` langsung |

---

## 6. Lifetimes & Borrow Checker (Kuliah 42)

**Lifetime** (`'input`) bukan mengubah lama hidup data, melainkan **menjelaskan hubungan masa hidup antar referensi** kepada compiler agar tidak pernah terjadi *dangling reference*.

```rust
pub fn select_longer_tracking_code<'input>(
    first_code: &'input str,
    second_code: &'input str,
) -> &'input str
```

### Tiga Aturan *Lifetime Elision*
Compiler menyisipkan lifetime otomatis jika:
1. Setiap parameter referensi mendapat lifetime masing-masing.
2. Jika hanya ada satu input lifetime, lifetime tersebut diterapkan ke semua output referensi.
3. Jika ada `&self` atau `&mut self`, lifetime `self` diterapkan ke semua output referensi.

---

## 7. Zero-Copy Parsing (Kuliah 43)

Dalam sistem logistik berthroughput tinggi seperti **CXB Parcels**, mem-parsing jutaan baris manifest tanpa mengalokasikan `String` baru per field menghemat memori dan CPU secara drastis.

Dengan menyimpan `&'input str` di dalam `ManifestEntry<'input>`, setiap field hanya berupa *(pointer, length)* yang menunjuk langsung ke buffer teks manifest asli.

---

## 8. Jebakan Umum (Common Pitfalls)

1. **Mengembalikan referensi ke variabel lokal**: Variabel lokal di-drop saat fungsi selesai; kembalikan tipe *owned* (`String`) atau pinjam dari parameter input.
2. **Menyalahgunakan `Deref` untuk pewarisan OOP**: `Deref` hanya cocok untuk *smart pointer* atau *newtype* transparan, bukan mensimulasikan *inheritance*.
3. **Alokasi tidak perlu di fungsi sanitasi**: Selalu pertimbangkan `Cow<'label, str>` saat sebagian besar input sudah bersih.
4. **Mengimplementasikan `Into` alih-alih `From`**: Selalu implementasikan `From<Source> for Target` karena Rust otomatis menyediakan `Into` secara gratis.
5. **Melupakan urutan `Ord` vs `Eq`**: Jika `Ord` membandingkan berdasarkan berat dan kode resi, pastikan `Eq` selaras agar pencarian biner dan `BTreeSet` tidak berperilaku aneh.
