use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/**
 * Daftar kode hub regional yang aktif di jaringan logistik CXB Parcels.
 */
const ACTIVE_HUB_CODES: [&str; 3] = ["JKT", "SUB", "BDG"];

/**
 * Tipe error domain terstruktur untuk proses penerimaan paket di depot CXB Parcels.
 * Memisahkan setiap penyebab kegagalan agar pemanggil dapat menanganinya secara presisi.
 */
#[derive(Debug, PartialEq, Eq)]
pub enum DepotError {
    EmptyTrackingCode,
    UnknownHubCode(String),
    InvalidWeightFormat(ParseIntError),
    OverweightParcel {
        tracking_code: String,
        actual_grams: u32,
        limit_grams: u32,
    },
}

impl fmt::Display for DepotError {
    /**
     * Memformat pesan error `DepotError` agar jelas dibaca oleh operator depot dan log sistem.
     */
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTrackingCode => write!(formatter, "Kode resi paket tidak boleh kosong"),
            Self::UnknownHubCode(hub_code) => {
                write!(
                    formatter,
                    "Kode hub tujuan '{hub_code}' tidak terdaftar di CXB Parcels"
                )
            }
            Self::InvalidWeightFormat(parse_error) => {
                write!(formatter, "Gagal membaca angka berat paket: {parse_error}")
            }
            Self::OverweightParcel {
                tracking_code,
                actual_grams,
                limit_grams,
            } => write!(
                formatter,
                "Paket {tracking_code} ({actual_grams}g) melebihi batas berat {limit_grams}g"
            ),
        }
    }
}

impl Error for DepotError {
    /**
     * Mengembalikan referensi error sumber asli untuk mendukung rantai observabilitas error.
     */
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidWeightFormat(parse_error) => Some(parse_error),
            Self::EmptyTrackingCode | Self::UnknownHubCode(_) | Self::OverweightParcel { .. } => {
                None
            }
        }
    }
}

impl From<ParseIntError> for DepotError {
    /**
     * Mengonversi `ParseIntError` secara otomatis menjadi `DepotError::InvalidWeightFormat`
     * sehingga operator `?` dapat digunakan langsung saat mem-parsing berat paket.
     */
    fn from(parse_error: ParseIntError) -> Self {
        Self::InvalidWeightFormat(parse_error)
    }
}

/**
 * Data paket yang telah lolos seluruh pemeriksaan penerimaan (*intake*) di depot CXB Parcels.
 */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepotIntakeRecord {
    pub tracking_code: String,
    pub destination_hub: String,
    pub weight_grams: u32,
}

/**
 * Memproses penerimaan paket baru dengan validasi kode resi, hub tujuan, format berat,
 * dan batas berat maksimum menggunakan tipe error kustom `DepotError`.
 */
pub fn intake_parcel(
    tracking_code: &str,
    destination_hub: &str,
    raw_weight_grams: &str,
    limit_grams: u32,
) -> Result<DepotIntakeRecord, DepotError> {
    let normalized_code = tracking_code.trim();

    if normalized_code.is_empty() {
        return Err(DepotError::EmptyTrackingCode);
    }

    let normalized_hub = destination_hub.trim().to_uppercase();

    if !ACTIVE_HUB_CODES.contains(&normalized_hub.as_str()) {
        return Err(DepotError::UnknownHubCode(normalized_hub));
    }

    let weight_grams: u32 = raw_weight_grams.trim().parse()?;

    if weight_grams > limit_grams {
        return Err(DepotError::OverweightParcel {
            tracking_code: normalized_code.to_string(),
            actual_grams: weight_grams,
            limit_grams,
        });
    }

    Ok(DepotIntakeRecord {
        tracking_code: normalized_code.to_string(),
        destination_hub: normalized_hub,
        weight_grams,
    })
}

/**
 * Menjalankan demonstrasi Kuliah 28 tentang pembuatan custom error type `DepotError`
 * beserta trait `Display`, `std::error::Error`, dan `From`.
 */
pub fn run() {
    let intake_cases = [
        ("CXB-501", "jkt", "1800"),
        ("", "SUB", "1200"),
        ("CXB-502", "DPS", "1200"),
        ("CXB-503", "BDG", "berat-tidak-valid"),
        ("CXB-504", "SUB", "18000"),
    ];

    for (tracking_code, destination_hub, raw_weight) in intake_cases {
        match intake_parcel(tracking_code, destination_hub, raw_weight, 15_000) {
            Ok(record) => {
                println!(
                    "  Diterima: {} -> Hub {} ({}g)",
                    record.tracking_code, record.destination_hub, record.weight_grams
                );
            }
            Err(depot_error) => {
                println!("  Gagal: {depot_error}");

                if let Some(root_cause) = depot_error.source() {
                    println!("    Akar penyebab: {root_cause}");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan penerimaan paket valid menormalisasi kode hub menjadi huruf kapital.
     */
    #[test]
    fn accepts_valid_parcel_intake() {
        let record = intake_parcel("CXB-501", "bdg", "2500", 15_000)
            .expect("Paket valid seharusnya lolos penerimaan");

        assert_eq!(record.tracking_code, "CXB-501");
        assert_eq!(record.destination_hub, "BDG");
        assert_eq!(record.weight_grams, 2_500);
    }

    /**
     * Memastikan setiap varian `DepotError` terbentuk dengan tepat dan menampilkan pesan informatif.
     */
    #[test]
    fn returns_structured_depot_errors() {
        let empty_result = intake_parcel("  ", "JKT", "500", 10_000);
        assert_eq!(empty_result, Err(DepotError::EmptyTrackingCode));

        let hub_result = intake_parcel("CXB-502", "MDN", "500", 10_000);
        assert_eq!(
            hub_result,
            Err(DepotError::UnknownHubCode(String::from("MDN")))
        );

        let overweight_result = intake_parcel("CXB-504", "SUB", "12000", 10_000);
        assert_eq!(
            overweight_result,
            Err(DepotError::OverweightParcel {
                tracking_code: String::from("CXB-504"),
                actual_grams: 12_000,
                limit_grams: 10_000,
            })
        );
    }

    /**
     * Memastikan konversi `From<ParseIntError>` bekerja otomatis melalui operator `?`
     * dan mempertahankan `Error::source()`.
     */
    #[test]
    fn converts_parse_int_error_and_exposes_source() {
        let parse_result = intake_parcel("CXB-503", "JKT", "lima-ratus", 10_000);
        let depot_error = parse_result.expect_err("Format angka salah seharusnya gagal");

        assert!(matches!(depot_error, DepotError::InvalidWeightFormat(_)));
        assert!(depot_error.source().is_some());
        assert!(
            depot_error
                .to_string()
                .contains("Gagal membaca angka berat paket")
        );
    }
}
