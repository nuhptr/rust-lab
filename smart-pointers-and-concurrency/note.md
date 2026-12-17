# Modul 10: Smart Pointers & Concurrency (Kuliah 48–54)

Catatan belajar komprehensif untuk **Smart Pointers (`Box`, `Rc`, `RefCell`, `Cell`, `Weak`)**, **OS Threads**, **Channels (`mpsc`)**, **Shared State (`Arc`, `Mutex`, `RwLock`)**, **Atomics & Deadlock Avoidance**, serta **Multi-threaded TCP Server** pada domain **CXB Parcels**.

---

## 1. Smart Pointers: `Box<T>` dan `Rc<T>` (Kuliah 48)

Berbeda dari referensi biasa (`&T`) yang hanya meminjam data, **smart pointer** memiliki (*own*) data di heap dan membawa metadata atau aturan kepemilikan tambahan.

| Tipe | Kepemilikan | Lokasi & Biaya | Kasus Penggunaan CXB Parcels |
| :--- | :--- | :--- | :--- |
| `Box<Item>` | Pemilik tunggal | Alokasi heap sederhana | Struktur rekursif seperti rantai rute `RouteSegment` atau `Box<dyn Trait>` |
| `Rc<Item>` | Banyak pemilik (single-thread) | Reference count non-atomik | Berbagi simpul hub pengiriman dalam satu thread |
| `Arc<Item>` | Banyak pemilik (multi-thread) | Reference count atomik | Berbagi state lintas OS thread |

---

## 2. Interior Mutability & Mencegah Siklus Memori: `Cell`, `RefCell`, `Weak` (Kuliah 49)

Rust memungkinkan mutasi di balik referensi baca-saja melalui pola **interior mutability**:

- **`Cell<Item>`**: Untuk tipe `Copy` (`u32`, `bool`). Mengganti nilai secara langsung tanpa panic runtime.
- **`RefCell<Item>`**: Memeriksa aturan borrow (*satu penulis ATAU banyak pembaca*) pada **runtime**. Melanggar aturan memicu panic.
- **`Weak<Item>`**: Referensi non-owning dari `Rc::downgrade` yang **tidak menaikkan strong count**. Wajib digunakan untuk tautan anak-ke-induk (*child -> parent*) agar tidak terjadi *reference cycle* (kebocoran memori).

---

## 3. OS Threads dengan `std::thread::spawn` (Kuliah 50)

Rust menggunakan model thread 1:1 terhadap thread sistem operasi.

```rust
let worker_handle = std::thread::spawn(move || {
    // `move` memindahkan kepemilikan data ke dalam closure thread baru
});
worker_handle.join().expect("thread pekerja tidak boleh panic");
```

### Marker Traits `Send` dan `Sync`
- **`Send`**: Aman memindahkan kepemilikan nilai ke thread lain (`Rc` bukan `Send`; `Arc` adalah `Send`).
- **`Sync`**: Aman berbagi referensi `&Item` lintas thread (`RefCell` bukan `Sync`; `Mutex` adalah `Sync`).

---

## 4. Komunikasi Lintas Thread dengan Channels (`mpsc`) (Kuliah 51)

`std::sync::mpsc` (*Multiple Producer, Single Consumer*) mendorong filosofi: *"Jangan berkomunikasi dengan berbagi memori; bagikan memori dengan berkomunikasi."*

- `sender.clone()` memungkinkan banyak jalur pemindai (*scanner lane*) mengirim paket ke satu agregator pusat.
- **Penting**: Drop `sender` asli di thread utama agar loop `for event in receiver` berhenti otomatis ketika semua thread pekerja selesai.

---

## 5. Shared State: `Arc<Mutex<T>>` dan `Arc<RwLock<T>>` (Kuliah 52)

| Primitif | Akses Bersamaan | Kapan Digunakan |
| :--- | :--- | :--- |
| `Mutex<Item>` | Hanya 1 thread pada satu waktu | State yang sering dimodifikasi (contoh: `DispatchLedger`) |
| `RwLock<Item>` | Banyak pembaca **ATAU** 1 penulis | Tabel rute / konfigurasi yang dominan dibaca (*read-heavy*) |

---

## 6. Atomics & Penghindaran Deadlock (Kuliah 53)

### Atomics (`AtomicUsize`)
Untuk penghitung sederhana seperti total paket terpindai, `AtomicUsize` jauh lebih cepat daripada `Mutex` karena memanfaatkan instruksi CPU atomik tanpa *blocking lock*.

### Deadlock Avoidance: Lock Ordering
Deadlock klasik terjadi ketika Thread A mengunci `Vault 1` lalu menunggu `Vault 2`, sementara Thread B mengunci `Vault 2` lalu menunggu `Vault 1`.

**Solusi deterministik**: Selalu urutkan perolehan kunci secara konsisten (misalnya berdasarkan alamat pointer `Arc::as_ptr` atau ID unik) sebelum memanggil `.lock()`.

---

## 7. Multi-Threaded TCP Scanner Server (Kuliah 54)

`std::net::TcpListener` memungkinkan server menerima koneksi TCP dan menugaskan tiap klien ke thread pekerja terpisah.

- Di lingkungan pengujian dan demo otomatis, selalu bind ke **`127.0.0.1:0`** agar sistem operasi memilih *ephemeral port* yang bebas tabrakan.
- Batasi jumlah permintaan atau gunakan mekanisme shutdown terstruktur agar tes selesai deterministik tanpa menggantung (*hang*).

---

## 8. Jebakan Umum (Common Pitfalls)

1. **Lupa men-drop `sender` asli pada `mpsc`**: Loop penerima (`receiver`) akan menunggu selamanya karena mengira masih ada pengirim aktif.
2. **Menyimpan `MutexGuard` terlalu lama**: Jangan menahan lock sambil melakukan I/O jaringan atau sleep; batasi scope lock dengan blok `{ ... }`.
3. **Reference cycle `Rc<RefCell<...>>`**: Gunakan `Weak` untuk relasi balik (`parent_hub`) agar memori langsung dibebaskan saat root di-drop.
4. **Menggunakan `Mutex<usize>` untuk penghitung tunggal**: Lebih idiomatik dan bebas lock jika menggunakan `AtomicUsize`.
5. **Hardcode port TCP seperti `:8080` di unit test**: Rentan gagal `AddrInUse` saat tes berjalan paralel; selalu gunakan `127.0.0.1:0`.
