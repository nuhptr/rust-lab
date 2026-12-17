/**
 * Kebijakan kapasitas berat maksimum di depot CXB Parcels.
 * Menjaga invarian bahwa batas berat depot harus selalu lebih besar dari nol.
 */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepotCapacityPolicy {
    pub max_parcel_weight_grams: u32,
}

impl DepotCapacityPolicy {
    /**
     * Membuat kebijakan kapasitas depot baru.
     * Memicu `panic!` jika konfigurasi batas berat bernilai nol karena merupakan
     * pelanggaran invarian sistem (*unrecoverable programmer/config error*).
     */
    pub fn new(max_parcel_weight_grams: u32) -> Self {
        assert!(
            max_parcel_weight_grams > 0,
            "Konfigurasi tidak valid: batas berat depot harus lebih besar dari 0 gram"
        );

        Self {
            max_parcel_weight_grams,
        }
    }
}

/**
 * Mengurai string input berat paket dari pemindai timbangan menjadi angka `u32` (gram).
 * Mengembalikan `Result` karena kesalahan format input eksternal dapat dipulihkan.
 */
pub fn parse_weight_grams(raw_weight: &str) -> Result<u32, String> {
    let trimmed_weight = raw_weight.trim();

    trimmed_weight.parse::<u32>().map_err(|parse_error| {
        format!("Format berat '{trimmed_weight}' tidak valid: {parse_error}")
    })
}

/**
 * Memvalidasi bahwa berat paket lebih dari nol dan tidak melampaui batas kapasitas depot.
 */
pub fn validate_parcel_weight(weight_grams: u32, max_allowed_grams: u32) -> Result<u32, String> {
    if weight_grams == 0 {
        return Err(String::from("Berat paket tidak boleh 0 gram"));
    }

    if weight_grams > max_allowed_grams {
        return Err(format!(
            "Berat paket {weight_grams}g melebihi batas depot {max_allowed_grams}g"
        ));
    }

    Ok(weight_grams)
}

/**
 * Menghitung tarif pengiriman paket dalam rupiah dengan merangkai parsing dan validasi
 * menggunakan operator propagasi `?`.
 */
pub fn calculate_shipping_tariff(
    raw_weight: &str,
    policy: DepotCapacityPolicy,
) -> Result<u32, String> {
    let parsed_weight = parse_weight_grams(raw_weight)?;
    let validated_weight = validate_parcel_weight(parsed_weight, policy.max_parcel_weight_grams)?;
    let billed_kilograms = validated_weight.div_ceil(1_000);
    let base_fee_rupiah = 12_000;
    let per_kilogram_rupiah = 5_000;

    Ok(base_fee_rupiah + (billed_kilograms * per_kilogram_rupiah))
}

/**
 * Menjalankan demonstrasi Kuliah 26–27 tentang `Result<T, E>`, batas penggunaan `panic!`,
 * dan propagasi error menggunakan operator `?`.
 */
pub fn run() {
    let policy = DepotCapacityPolicy::new(20_000);
    let weight_samples = ["2400", "0", "25000", "dua-kilo"];

    for raw_weight in weight_samples {
        match calculate_shipping_tariff(raw_weight, policy) {
            Ok(tariff_rupiah) => {
                println!("  Input '{raw_weight}' -> Tarif pengiriman: Rp{tariff_rupiah}");
            }
            Err(error_message) => {
                println!("  Input '{raw_weight}' -> Ditolak: {error_message}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan perhitungan tarif berhasil saat input valid dan berada dalam batas kapasitas.
     */
    #[test]
    fn calculates_tariff_for_valid_weight() {
        let policy = DepotCapacityPolicy::new(10_000);
        let tariff_result = calculate_shipping_tariff("2400", policy);

        assert_eq!(tariff_result, Ok(27_000));
    }

    /**
     * Memastikan operator `?` meneruskan error parsing maupun error batas berat.
     */
    #[test]
    fn propagates_parse_and_validation_errors() {
        let policy = DepotCapacityPolicy::new(5_000);

        let parse_failure = calculate_shipping_tariff("abc", policy);
        let zero_failure = calculate_shipping_tariff("0", policy);
        let overweight_failure = calculate_shipping_tariff("8000", policy);

        assert!(parse_failure.is_err());
        assert!(zero_failure.is_err());
        assert!(overweight_failure.is_err());
    }

    /**
     * Memastikan pelanggaran invarian kapasitas nol langsung memicu panic.
     */
    #[test]
    #[should_panic(expected = "batas berat depot harus lebih besar dari 0 gram")]
    fn panics_when_depot_capacity_is_zero() {
        let _invalid_policy = DepotCapacityPolicy::new(0);
    }
}
