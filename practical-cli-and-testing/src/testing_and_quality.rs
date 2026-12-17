use std::fmt;

/**
Batas berat maksimum per paket standar CXB Parcels dalam satuan gram (50 kg).
*/
pub const MAX_PARCEL_WEIGHT_GRAMS: u32 = 50_000;

/**
Pilihan tingkat kecepatan layanan pengiriman CXB Parcels.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceTier {
    Regular,
    Express,
    SameDay,
}

/**
Rincian hasil kalkulasi tarif pengiriman paket dalam satuan Rupiah.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShippingQuote {
    pub base_cost_rupiah: u64,
    pub weight_surcharge_rupiah: u64,
    pub total_cost_rupiah: u64,
}

/**
Kesalahan validasi saat menghitung tarif pengiriman paket.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RateCalculationError {
    ZeroWeight,
    OverweightLimit { max_grams: u32, actual_grams: u32 },
}

impl fmt::Display for RateCalculationError {
    /**
    Memformat pesan kesalahan kalkulasi tarif agar mudah dibaca pengguna.
    */
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroWeight => formatter.write_str("berat paket tidak boleh nol"),
            Self::OverweightLimit {
                max_grams,
                actual_grams,
            } => write!(
                formatter,
                "berat paket {actual_grams}g melebihi batas maksimum {max_grams}g"
            ),
        }
    }
}

impl std::error::Error for RateCalculationError {}

/**
Menghitung rincian ongkos kirim CXB Parcels berdasarkan berat (dibulatkan ke atas
per kilogram) dan tingkat layanan dengan validasi batas berat yang ketat.
*/
pub fn calculate_shipping_quote(
    weight_grams: u32,
    service_tier: ServiceTier,
) -> Result<ShippingQuote, RateCalculationError> {
    if weight_grams == 0 {
        return Err(RateCalculationError::ZeroWeight);
    }

    if weight_grams > MAX_PARCEL_WEIGHT_GRAMS {
        return Err(RateCalculationError::OverweightLimit {
            max_grams: MAX_PARCEL_WEIGHT_GRAMS,
            actual_grams: weight_grams,
        });
    }

    let (base_cost_rupiah, rate_per_kilogram) = match service_tier {
        ServiceTier::Regular => (10_000, 6_000),
        ServiceTier::Express => (18_000, 9_500),
        ServiceTier::SameDay => (30_000, 14_000),
    };

    let chargeable_kilograms = u64::from(weight_grams).div_ceil(1_000);
    let weight_surcharge_rupiah = chargeable_kilograms * rate_per_kilogram;
    let total_cost_rupiah = base_cost_rupiah + weight_surcharge_rupiah;

    Ok(ShippingQuote {
        base_cost_rupiah,
        weight_surcharge_rupiah,
        total_cost_rupiah,
    })
}

/**
Varian pembungkus ketat yang langsung memicu panic apabila berat paket nol,
digunakan untuk mendemonstrasikan pengujian kontrak dengan `#[should_panic]`.
*/
pub fn calculate_shipping_quote_or_panic(
    weight_grams: u32,
    service_tier: ServiceTier,
) -> ShippingQuote {
    assert!(weight_grams > 0, "berat paket tidak boleh nol");

    calculate_shipping_quote(weight_grams, service_tier)
        .expect("berat paket melampaui batas maksimum pengiriman")
}

/**
Mengembalikan daftar periksa quality gate wajib sebelum kode Rust di-commit atau dirilis.
*/
pub fn quality_gate_checklist() -> &'static [&'static str] {
    &[
        "cargo fmt --check (konsistensi format otomatis)",
        "cargo clippy --all-targets -- -D warnings (nol warning lint)",
        "cargo test (unit test, boundary test, dan doc test lulus)",
        "cargo doc --no-deps (dokumentasi API terbangun tanpa tautan rusak)",
    ]
}

/**
Mendemonstrasikan kalkulasi tarif pengiriman CXB Parcels beserta ringkasan
quality gate (`rustfmt`, `clippy`, `cargo test`, `cargo doc`).
*/
pub fn run_demo() {
    let sample_scenarios = [
        (750, ServiceTier::Regular),
        (1_250, ServiceTier::Express),
        (3_000, ServiceTier::SameDay),
    ];

    for (weight_grams, service_tier) in sample_scenarios {
        match calculate_shipping_quote(weight_grams, service_tier) {
            Ok(quote) => {
                println!(
                    "  Tier {:?} ({weight_grams}g): dasar Rp{} + berat Rp{} = total Rp{}",
                    service_tier,
                    quote.base_cost_rupiah,
                    quote.weight_surcharge_rupiah,
                    quote.total_cost_rupiah
                );
            }
            Err(error) => {
                println!("  Gagal menghitung tarif: {error}");
            }
        }
    }

    let strict_quote = calculate_shipping_quote_or_panic(500, ServiceTier::Regular);
    println!(
        "  Kontrak ketat (500g Regular): total Rp{}",
        strict_quote.total_cost_rupiah
    );

    println!("Daftar Quality Gate Rust:");

    for checklist_item in quality_gate_checklist() {
        println!("  [x] {checklist_item}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_up_chargeable_kilograms_at_boundaries() {
        let one_gram = calculate_shipping_quote(1, ServiceTier::Regular).expect("1g harus valid");
        let exact_one_kilogram =
            calculate_shipping_quote(1_000, ServiceTier::Regular).expect("1000g harus valid");
        let slightly_over_one_kilogram =
            calculate_shipping_quote(1_001, ServiceTier::Regular).expect("1001g harus valid");

        assert_eq!(one_gram.total_cost_rupiah, 16_000);
        assert_eq!(exact_one_kilogram.total_cost_rupiah, 16_000);
        assert_eq!(slightly_over_one_kilogram.total_cost_rupiah, 22_000);
    }

    #[test]
    fn differentiates_tariffs_across_service_tiers() {
        let regular =
            calculate_shipping_quote(2_000, ServiceTier::Regular).expect("regular harus valid");
        let express =
            calculate_shipping_quote(2_000, ServiceTier::Express).expect("express harus valid");
        let same_day =
            calculate_shipping_quote(2_000, ServiceTier::SameDay).expect("same day harus valid");

        assert!(regular.total_cost_rupiah < express.total_cost_rupiah);
        assert!(express.total_cost_rupiah < same_day.total_cost_rupiah);
        assert_eq!(same_day.total_cost_rupiah, 58_000);
    }

    #[test]
    fn rejects_zero_and_overweight_parcels() {
        assert_eq!(
            calculate_shipping_quote(0, ServiceTier::Regular),
            Err(RateCalculationError::ZeroWeight)
        );
        assert_eq!(
            calculate_shipping_quote(MAX_PARCEL_WEIGHT_GRAMS + 1, ServiceTier::Express),
            Err(RateCalculationError::OverweightLimit {
                max_grams: MAX_PARCEL_WEIGHT_GRAMS,
                actual_grams: MAX_PARCEL_WEIGHT_GRAMS + 1,
            })
        );
    }

    #[test]
    #[should_panic(expected = "berat paket tidak boleh nol")]
    fn panics_when_strict_quote_receives_zero_weight() {
        let _ = calculate_shipping_quote_or_panic(0, ServiceTier::Regular);
    }

    #[test]
    fn includes_all_core_quality_gates() {
        let checklist = quality_gate_checklist();

        assert_eq!(checklist.len(), 4);
        assert!(checklist.iter().any(|item| item.contains("clippy")));
    }
}
