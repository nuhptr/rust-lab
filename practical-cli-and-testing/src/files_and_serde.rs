use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/**
Representasi satu catatan paket CXB Parcels yang dapat diserialisasi ke JSON
maupun dideserialisasi kembali dari file penyimpanan lokal.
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
Tipe kesalahan terpadu untuk operasi baca/tulis file dan parsing JSON manifest.
*/
#[derive(Debug)]
pub enum StorageError {
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl fmt::Display for StorageError {
    /**
    Menampilkan deskripsi kesalahan penyimpanan file atau format JSON.
    */
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(io_error) => write!(formatter, "Kesalahan I/O file: {io_error}"),
            Self::Json(json_error) => write!(formatter, "Kesalahan serialisasi JSON: {json_error}"),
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
Menyusun jalur file sementara yang unik di `std::env::temp_dir()` menggunakan
PID proses dan label khusus agar tidak saling bertabrakan saat pengujian paralel.
*/
pub fn build_temp_manifest_path(unique_tag: &str) -> PathBuf {
    let process_identifier = std::process::id();
    let file_name = format!("cxb_manifest_{process_identifier}_{unique_tag}.json");

    std::env::temp_dir().join(file_name)
}

/**
Menserialisasi `ParcelManifestFile` menjadi JSON berformat rapi dan menyimpannya
ke jalur file tujuan.
*/
pub fn save_manifest_to_file(
    file_path: &Path,
    manifest: &ParcelManifestFile,
) -> Result<(), StorageError> {
    let json_payload = serde_json::to_string_pretty(manifest)?;
    fs::write(file_path, json_payload)?;

    Ok(())
}

/**
Membaca isi file JSON dari disk lalu mendeserialisasinya kembali menjadi
struktur `ParcelManifestFile`.
*/
pub fn load_manifest_from_file(file_path: &Path) -> Result<ParcelManifestFile, StorageError> {
    let raw_json = fs::read_to_string(file_path)?;
    let manifest = serde_json::from_str(&raw_json)?;

    Ok(manifest)
}

/**
Mendemonstrasikan penyimpanan dan pembacaan manifest paket CXB Parcels
ke file sementara di `std::env::temp_dir()`, lalu membersihkannya kembali.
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

    let temp_path = build_temp_manifest_path("demo");

    match save_manifest_to_file(&temp_path, &sample_manifest) {
        Ok(()) => {
            println!("Manifest tersimpan sementara di: {}", temp_path.display());

            match load_manifest_from_file(&temp_path) {
                Ok(loaded_manifest) => {
                    println!(
                        "Berhasil memuat ulang hub '{}' dengan {} paket.",
                        loaded_manifest.hub_name,
                        loaded_manifest.parcels.len()
                    );
                }
                Err(error) => {
                    println!("Gagal membaca ulang manifest: {error}");
                }
            }
        }
        Err(error) => {
            println!("Gagal menyimpan manifest: {error}");
        }
    }

    let _ = fs::remove_file(&temp_path);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_manifest_json_through_temp_file() {
        let original_manifest = ParcelManifestFile {
            hub_name: String::from("Hub-Surabaya"),
            parcels: vec![ParcelRecord {
                tracking_code: String::from("CXB-TEST-01"),
                recipient_name: String::from("Dina Pratama"),
                destination_city: String::from("Denpasar"),
                weight_grams: 950,
                is_express: true,
            }],
        };

        let temp_path = build_temp_manifest_path("roundtrip_test");
        save_manifest_to_file(&temp_path, &original_manifest)
            .expect("penyimpanan manifest harus berhasil");

        let loaded_manifest =
            load_manifest_from_file(&temp_path).expect("pembacaan manifest harus berhasil");

        let _ = fs::remove_file(&temp_path);

        assert_eq!(loaded_manifest, original_manifest);
        assert!(!temp_path.exists());
    }

    #[test]
    fn returns_json_error_for_corrupted_file_content() {
        let temp_path = build_temp_manifest_path("corrupted_json_test");
        fs::write(&temp_path, "{ not valid json }").expect("tulis file rusak harus berhasil");

        let load_result = load_manifest_from_file(&temp_path);
        let _ = fs::remove_file(&temp_path);

        assert!(matches!(load_result, Err(StorageError::Json(_))));
    }
}
