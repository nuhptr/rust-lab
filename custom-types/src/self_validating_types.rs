use std::fmt;

/**
 * Batas minimum berat paket CXB Parcels dalam gram (1 gram).
 */
pub const MIN_VALID_WEIGHT_GRAMS: u32 = 1;

/**
 * Batas maksimum berat paket CXB Parcels dalam gram (30 kilogram).
 */
pub const MAX_VALID_WEIGHT_GRAMS: u32 = 30_000;

/**
 * Tipe domain validasi mandiri (*Newtype*) untuk nomor resi CXB Parcels.
 * Field internal bersifat privat sehingga setiap instans `TrackingNumber` yang ada
 * di memori dijamin telah memenuhi aturan format `CXB-...` yang valid.
 */
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrackingNumber(String);

impl TrackingNumber {
    /**
     * Mem-parsing dan memvalidasi nomor resi CXB Parcels saat konstruksi.
     * Menolak teks kosong, awalan selain `CXB-`, panjang kurang dari 8 karakter,
     * atau karakter di luar huruf kapital ASCII, angka, dan tanda hubung `-`.
     */
    pub fn parse(raw_code: &str) -> Result<Self, String> {
        let normalized_code = raw_code.trim();

        if !normalized_code.starts_with("CXB-") {
            return Err(format!(
                "Nomor resi '{normalized_code}' harus diawali 'CXB-'"
            ));
        }

        if normalized_code.len() < 8 {
            return Err(format!(
                "Nomor resi '{normalized_code}' terlalu pendek (minimal 8 karakter)"
            ));
        }

        let has_only_valid_chars = normalized_code.bytes().all(|byte_value| {
            byte_value.is_ascii_uppercase() || byte_value.is_ascii_digit() || byte_value == b'-'
        });

        if !has_only_valid_chars {
            return Err(format!(
                "Nomor resi '{normalized_code}' hanya boleh berisi huruf kapital ASCII, angka, dan '-'"
            ));
        }

        Ok(Self(normalized_code.to_string()))
    }

    /**
     * Mengembalikan representasi `&str` dari nomor resi yang sudah tervalidasi.
     */
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TrackingNumber {
    /**
     * Menampilkan nomor resi tervalidasi langsung tanpa pembungkus tipe.
     */
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/**
 * Tipe domain validasi mandiri (*Newtype*) untuk berat paket dalam gram.
 * Menjamin nilai berat selalu berada pada rentang inklusif `1..=30_000` gram.
 */
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ParcelWeightGrams(u32);

impl ParcelWeightGrams {
    /**
     * Membuat `ParcelWeightGrams` tervalidasi jika berat berada dalam rentang operasional.
     */
    pub fn try_new(weight_grams: u32) -> Result<Self, String> {
        if !(MIN_VALID_WEIGHT_GRAMS..=MAX_VALID_WEIGHT_GRAMS).contains(&weight_grams) {
            return Err(format!(
                "Berat {weight_grams}g di luar rentang valid ({MIN_VALID_WEIGHT_GRAMS}..={MAX_VALID_WEIGHT_GRAMS}g)"
            ));
        }

        Ok(Self(weight_grams))
    }

    /**
     * Mengembalikan nilai mentah berat paket dalam gram.
     */
    pub fn value(self) -> u32 {
        self.0
    }

    /**
     * Menghitung berat tertagih dalam kilogram bulat ke atas (dijamin minimal 1 kg).
     */
    pub fn billable_kilograms(self) -> u32 {
        self.0.div_ceil(1_000)
    }
}

impl fmt::Display for ParcelWeightGrams {
    /**
     * Menampilkan berat paket beserta satuan gramnya.
     */
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}g", self.0)
    }
}

/**
 * Menggabungkan dua *newtype* tervalidasi sehingga setiap `ValidatedShipment` yang
 * diterima layanan hilir tidak perlu lagi mengulang validasi resi maupun berat.
 */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedShipment {
    tracking_number: TrackingNumber,
    parcel_weight: ParcelWeightGrams,
}

impl ValidatedShipment {
    /**
     * Membentuk pengiriman tervalidasi dari nomor resi dan berat yang sudah lulus validasi.
     */
    pub fn new(tracking_number: TrackingNumber, parcel_weight: ParcelWeightGrams) -> Self {
        Self {
            tracking_number,
            parcel_weight,
        }
    }

    /**
     * Menghasilkan label ringkas siap cetak tanpa perlu mengecek ulang validitas data.
     */
    pub fn dispatch_label(&self) -> String {
        format!(
            "{} | {} ({} kg tertagih)",
            self.tracking_number,
            self.parcel_weight,
            self.parcel_weight.billable_kilograms()
        )
    }
}

/**
 * Menjalankan demonstrasi Kuliah 24 mengenai pola *Newtype* ("Parse, Don't Validate")
 * pada `TrackingNumber` dan `ParcelWeightGrams`.
 */
pub fn run_demo() {
    let valid_tracking = TrackingNumber::parse("CXB-JKT-9042");
    let invalid_tracking = TrackingNumber::parse("BAD-123");
    let valid_weight = ParcelWeightGrams::try_new(3_400);
    let zero_weight = ParcelWeightGrams::try_new(0);

    println!("Tracking valid: {valid_tracking:?}");
    println!("Tracking ditolak: {invalid_tracking:?}");
    println!("Berat valid: {valid_weight:?}");
    println!("Berat nol ditolak: {zero_weight:?}");

    if let (Ok(tracking_number), Ok(parcel_weight)) = (valid_tracking, valid_weight) {
        println!(
            "Nilai tervalidasi -> kode: {}, berat mentah: {}g",
            tracking_number.as_str(),
            parcel_weight.value()
        );

        let shipment = ValidatedShipment::new(tracking_number, parcel_weight);
        println!(
            "Label pengiriman terjamin valid: {}",
            shipment.dispatch_label()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan `TrackingNumber::parse` menerima kode sah dan menolak format melanggar invarian.
     */
    #[test]
    fn tracking_number_enforces_domain_invariants() {
        let valid_code = TrackingNumber::parse("  CXB-SBY-4401  ").expect("kode valid");
        assert_eq!(valid_code.as_str(), "CXB-SBY-4401");
        assert_eq!(valid_code.to_string(), "CXB-SBY-4401");

        assert!(TrackingNumber::parse("JNE-SBY-4401").is_err());
        assert!(TrackingNumber::parse("CXB-12").is_err());
        assert!(TrackingNumber::parse("CXB-sby-4401").is_err());
    }

    /**
     * Memastikan `ParcelWeightGrams::try_new` menolak berat nol dan berat melebihi batas.
     */
    #[test]
    fn parcel_weight_enforces_range_bounds() {
        assert!(ParcelWeightGrams::try_new(0).is_err());
        assert!(ParcelWeightGrams::try_new(MAX_VALID_WEIGHT_GRAMS + 1).is_err());

        let valid_weight = ParcelWeightGrams::try_new(2_250).expect("berat valid");
        assert_eq!(valid_weight.value(), 2_250);
        assert_eq!(valid_weight.billable_kilograms(), 3);
        assert_eq!(valid_weight.to_string(), "2250g");
    }

    /**
     * Memastikan `ValidatedShipment` menghasilkan label dari komponen yang telah tervalidasi.
     */
    #[test]
    fn validated_shipment_formats_dispatch_label() {
        let tracking_number = TrackingNumber::parse("CXB-DPS-8810").expect("kode valid");
        let parcel_weight = ParcelWeightGrams::try_new(1_200).expect("berat valid");
        let shipment = ValidatedShipment::new(tracking_number, parcel_weight);

        assert_eq!(
            shipment.dispatch_label(),
            "CXB-DPS-8810 | 1200g (2 kg tertagih)"
        );
    }
}
