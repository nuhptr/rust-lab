use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/**
Representasi satu catatan paket CXB Parcels yang dapat diserialisasi ke JSON
maupun dideserialisasi kembali dari media penyimpanan manifest.
*/
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParcelRecord {
    pub tracking_code: String,
    pub recipient_name: String,
    pub destination_city: String,
    pub weight_grams: u32,
    pub is_express: bool,
}

/**
Struktur dokumen manifest JSON yang menyimpan daftar paket pada satu hub CXB Parcels.
*/
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParcelManifestFile {
    pub hub_name: String,
    pub parcels: Vec<ParcelRecord>,
}

/**
Tipe kesalahan terpadu untuk operasi penyimpanan, pembacaan, dan parsing JSON manifest.
*/
#[derive(Debug)]
pub enum StorageError {
    Io(std::io::Error),
    Json(serde_json::Error),
    NotFound(String),
}

impl fmt::Display for StorageError {
    /**
    Menampilkan deskripsi kesalahan penyimpanan file, format JSON, atau data tidak ditemukan.
    */
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(io_error) => write!(formatter, "Kesalahan I/O file: {io_error}"),
            Self::Json(json_error) => write!(formatter, "Kesalahan serialisasi JSON: {json_error}"),
            Self::NotFound(missing_message) => {
                write!(formatter, "Manifest tidak ditemukan: {missing_message}")
            }
        }
    }
}

impl std::error::Error for StorageError {}

impl From<std::io::Error> for StorageError {
    /**
    Mengonversi `std::io::Error` secara otomatis menjadi `StorageError::Io`
    saat menggunakan operator `?`.
    */
    fn from(io_error: std::io::Error) -> Self {
        Self::Io(io_error)
    }
}

impl From<serde_json::Error> for StorageError {
    /**
    Mengonversi `serde_json::Error` secara otomatis menjadi `StorageError::Json`
    saat menggunakan operator `?`.
    */
    fn from(json_error: serde_json::Error) -> Self {
        Self::Json(json_error)
    }
}

/**
Kontrak penyimpanan manifest paket CXB Parcels yang sempit dan terfokus (ISP & DIP)
agar alur kerja tingkat tinggi tidak bergantung langsung pada sistem berkas disk.
*/
pub trait ManifestStore {
    /**
    Menyimpan struktur `ParcelManifestFile` ke media penyimpanan yang diimplementasikan.
    */
    fn save_manifest(&self, manifest: &ParcelManifestFile) -> Result<(), StorageError>;

    /**
    Memuat kembali struktur `ParcelManifestFile` dari media penyimpanan yang diimplementasikan.
    */
    fn load_manifest(&self) -> Result<ParcelManifestFile, StorageError>;
}

/**
Adaptor penyimpanan konkret berbasis sistem berkas lokal yang menulis dan membaca
manifest paket CXB Parcels dalam format JSON di disk.
*/
pub struct FileManifestStore {
    file_path: PathBuf,
}

impl FileManifestStore {
    /**
    Membuat adaptor `FileManifestStore` baru yang menunjuk ke jalur file tujuan.
    */
    pub fn new(file_path: PathBuf) -> Self {
        Self { file_path }
    }

    /**
    Mengembalikan referensi jalur file yang dikelola oleh adaptor penyimpanan ini.
    */
    pub fn file_path(&self) -> &Path {
        &self.file_path
    }
}

impl ManifestStore for FileManifestStore {
    /**
    Menserialisasi `ParcelManifestFile` menjadi JSON berformat rapi dan menyimpannya
    ke jalur file tujuan di disk.
    */
    fn save_manifest(&self, manifest: &ParcelManifestFile) -> Result<(), StorageError> {
        let json_payload = serde_json::to_string_pretty(manifest)?;
        fs::write(&self.file_path, json_payload)?;

        Ok(())
    }

    /**
    Membaca isi file JSON dari disk lalu mendeserialisasinya kembali menjadi
    struktur `ParcelManifestFile`.
    */
    fn load_manifest(&self) -> Result<ParcelManifestFile, StorageError> {
        let raw_json = fs::read_to_string(&self.file_path)?;
        let manifest = serde_json::from_str(&raw_json)?;

        Ok(manifest)
    }
}

/**
Adaptor penyimpanan konkret berbasis memori (tanpa menyentuh disk) yang berguna
untuk pengujian alur kerja manifest CXB Parcels secara cepat dan deterministik.
*/
#[derive(Debug, Default)]
pub struct InMemoryManifestStore {
    serialized_payload: RefCell<Option<String>>,
}

impl InMemoryManifestStore {
    /**
    Membuat adaptor `InMemoryManifestStore` kosong di dalam memori.
    */
    pub fn new() -> Self {
        Self::default()
    }

    /**
    Membuat adaptor `InMemoryManifestStore` dengan muatan teks mentah tertentu
    untuk mensimulasikan kondisi JSON rusak pada pengujian otomatis.
    */
    #[cfg(test)]
    pub fn with_raw_payload(raw_payload: impl Into<String>) -> Self {
        Self {
            serialized_payload: RefCell::new(Some(raw_payload.into())),
        }
    }
}

impl ManifestStore for InMemoryManifestStore {
    /**
    Menserialisasi `ParcelManifestFile` menjadi JSON dan menyimpannya di dalam
    penyangga memori tanpa melakukan operasi I/O disk.
    */
    fn save_manifest(&self, manifest: &ParcelManifestFile) -> Result<(), StorageError> {
        let json_payload = serde_json::to_string_pretty(manifest)?;
        *self.serialized_payload.borrow_mut() = Some(json_payload);

        Ok(())
    }

    /**
    Mendeserialisasi muatan JSON yang tersimpan di memori kembali menjadi
    struktur `ParcelManifestFile`.
    */
    fn load_manifest(&self) -> Result<ParcelManifestFile, StorageError> {
        let stored_payload = self.serialized_payload.borrow();
        let raw_json = stored_payload.as_deref().ok_or_else(|| {
            StorageError::NotFound(String::from("Belum ada manifest tersimpan di memori"))
        })?;
        let manifest = serde_json::from_str(raw_json)?;

        Ok(manifest)
    }
}

/**
Menyusun jalur file sementara yang unik di `std::env::temp_dir()` menggunakan
PID proses dan label khusus agar tidak saling bertabrakan saat pengujian paralel.
*/
pub fn build_temporary_manifest_path(unique_tag: &str) -> PathBuf {
    let process_identifier = std::process::id();
    let file_name = format!("cxb_manifest_{process_identifier}_{unique_tag}.json");

    std::env::temp_dir().join(file_name)
}

/**
Alur kerja tingkat tinggi untuk menyimpan dan memuat ulang manifest paket melalui
abstraksi `ManifestStore` tanpa terikat pada implementasi penyimpanan konkret (DIP & OCP).
*/
pub fn sync_and_verify_manifest(
    manifest_store: &dyn ManifestStore,
    manifest: &ParcelManifestFile,
) -> Result<ParcelManifestFile, StorageError> {
    manifest_store.save_manifest(manifest)?;

    let reloaded_manifest = manifest_store.load_manifest()?;

    Ok(reloaded_manifest)
}

/**
Mendemonstrasikan sinkronisasi dan verifikasi manifest paket CXB Parcels
menggunakan adaptor `FileManifestStore` (file sementara yang dibersihkan)
dan `InMemoryManifestStore` melalui kontrak `ManifestStore` yang sama.
*/
pub fn run_demo() {
    let sample_manifest = ParcelManifestFile {
        hub_name: String::from("Hub-Jakarta-Timur"),
        parcels: vec![
            ParcelRecord {
                tracking_code: String::from("CXB-2026-401"),
                recipient_name: String::from("Rina Kartika"),
                destination_city: String::from("Bandung"),
                weight_grams: 1_200,
                is_express: true,
            },
            ParcelRecord {
                tracking_code: String::from("CXB-2026-402"),
                recipient_name: String::from("Budi Santoso"),
                destination_city: String::from("Surabaya"),
                weight_grams: 2_800,
                is_express: false,
            },
        ],
    };

    let temporary_path = build_temporary_manifest_path("demo");
    let file_store = FileManifestStore::new(temporary_path);

    match sync_and_verify_manifest(&file_store, &sample_manifest) {
        Ok(loaded_manifest) => {
            println!(
                "[FileManifestStore] Tersimpan di {} dan memuat ulang hub '{}' ({} paket).",
                file_store.file_path().display(),
                loaded_manifest.hub_name,
                loaded_manifest.parcels.len()
            );
        }
        Err(storage_error) => {
            println!("[FileManifestStore] Gagal menyinkronkan manifest: {storage_error}");
        }
    }

    let _ = fs::remove_file(file_store.file_path());

    let memory_store = InMemoryManifestStore::new();

    match sync_and_verify_manifest(&memory_store, &sample_manifest) {
        Ok(loaded_manifest) => {
            println!(
                "[InMemoryManifestStore] Terverifikasi di memori untuk hub '{}' ({} paket).",
                loaded_manifest.hub_name,
                loaded_manifest.parcels.len()
            );
        }
        Err(storage_error) => {
            println!("[InMemoryManifestStore] Gagal menyinkronkan manifest: {storage_error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
    Membuat contoh `ParcelManifestFile` standar yang dipakai ulang oleh unit test.
    */
    fn build_sample_manifest() -> ParcelManifestFile {
        ParcelManifestFile {
            hub_name: String::from("Hub-Surabaya"),
            parcels: vec![ParcelRecord {
                tracking_code: String::from("CXB-TEST-01"),
                recipient_name: String::from("Dina Pratama"),
                destination_city: String::from("Denpasar"),
                weight_grams: 950,
                is_express: true,
            }],
        }
    }

    #[test]
    fn syncs_and_verifies_manifest_through_file_store() {
        let original_manifest = build_sample_manifest();
        let temporary_path = build_temporary_manifest_path("roundtrip_test");
        let file_store = FileManifestStore::new(temporary_path);

        let loaded_manifest = sync_and_verify_manifest(&file_store, &original_manifest)
            .expect("sinkronisasi manifest ke file sementara harus berhasil");

        let _ = fs::remove_file(file_store.file_path());

        assert_eq!(loaded_manifest, original_manifest);
        assert!(!file_store.file_path().exists());
    }

    #[test]
    fn syncs_and_verifies_manifest_through_in_memory_store() {
        let original_manifest = build_sample_manifest();
        let memory_store = InMemoryManifestStore::new();

        let loaded_manifest = sync_and_verify_manifest(&memory_store, &original_manifest)
            .expect("sinkronisasi manifest di memori harus berhasil");

        assert_eq!(loaded_manifest, original_manifest);
    }

    #[test]
    fn returns_not_found_error_when_in_memory_store_is_empty() {
        let memory_store = InMemoryManifestStore::new();
        let load_result = memory_store.load_manifest();

        assert!(matches!(load_result, Err(StorageError::NotFound(_))));
    }

    #[test]
    fn returns_json_error_for_corrupted_file_content() {
        let temporary_path = build_temporary_manifest_path("corrupted_json_test");
        fs::write(&temporary_path, "{ not valid json }").expect("tulis file rusak harus berhasil");

        let file_store = FileManifestStore::new(temporary_path);
        let load_result = file_store.load_manifest();
        let _ = fs::remove_file(file_store.file_path());

        assert!(matches!(load_result, Err(StorageError::Json(_))));
    }

    #[test]
    fn returns_json_error_for_corrupted_in_memory_payload() {
        let memory_store = InMemoryManifestStore::with_raw_payload("{ not valid json }");
        let load_result = memory_store.load_manifest();

        assert!(matches!(load_result, Err(StorageError::Json(_))));
    }
}
