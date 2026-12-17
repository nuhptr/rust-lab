/**
 * Merepresentasikan satu entitas paket pengiriman pada sistem CXB Parcels
 * lengkap dengan identitas resi, kota tujuan, berat, dan penanda barang pecah belah.
 */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parcel {
    tracking_code: String,
    destination_city: String,
    weight_grams: u32,
    is_fragile: bool,
}

impl Parcel {
    /**
     * Membuat instans `Parcel` baru menggunakan fungsi terasosiasi (*associated function*)
     * sebagai konstruktor standar domain CXB Parcels.
     */
    pub fn new(
        tracking_code: &str,
        destination_city: &str,
        weight_grams: u32,
        is_fragile: bool,
    ) -> Self {
        Self {
            tracking_code: tracking_code.to_string(),
            destination_city: destination_city.to_string(),
            weight_grams,
            is_fragile,
        }
    }

    /**
     * Mengembalikan nomor resi paket melalui referensi *immutable* tanpa menyalin memori.
     */
    pub fn tracking_code(&self) -> &str {
        &self.tracking_code
    }

    /**
     * Mengembalikan kota tujuan pengiriman saat ini.
     */
    pub fn destination_city(&self) -> &str {
        &self.destination_city
    }

    /**
     * Mengembalikan berat paket dalam satuan gram.
     */
    pub fn weight_grams(&self) -> u32 {
        self.weight_grams
    }

    /**
     * Menghitung estimasi biaya kirim dalam Rupiah berdasarkan berat dan biaya penanganan
     * khusus untuk paket pecah belah (*fragile*).
     */
    pub fn calculate_shipping_fee_idr(&self) -> u64 {
        let billed_kilograms = u64::from(self.weight_grams.div_ceil(1_000));
        let base_cost = billed_kilograms * 12_000;
        let fragile_handling_fee = if self.is_fragile { 8_000 } else { 0 };

        base_cost + fragile_handling_fee
    }

    /**
     * Mengalihkan kota tujuan paket secara *in-place* menggunakan referensi *mutable*
     * ketika pelanggan mengajukan perubahan alamat sebelum keberangkatan.
     */
    pub fn reroute_destination(&mut self, new_destination_city: &str) {
        self.destination_city = new_destination_city.to_string();
    }

    /**
     * Memperbarui berat paket setelah penimbangan ulang di hub sortir.
     */
    pub fn update_measured_weight(&mut self, measured_weight_grams: u32) {
        self.weight_grams = measured_weight_grams;
    }

    /**
     * Mengonsumsi `Parcel` (`self`) untuk menghasilkan catatan arsip akhir sehingga
     * instans paket tidak dapat dimutasi lagi sesudah disegel.
     */
    pub fn into_dispatch_record(self) -> String {
        let total_fee = self.calculate_shipping_fee_idr();

        format!(
            "DISPATCH[{}] tujuan={} berat={}g tarif=Rp{}",
            self.tracking_code, self.destination_city, self.weight_grams, total_fee
        )
    }
}

/**
 * Menjalankan demonstrasi Kuliah 21 mengenai pembuatan `struct`, penggunaan `#[derive]`,
 * serta metode `&self`, `&mut self`, dan `self`.
 */
pub fn run_demo() {
    let mut parcel = Parcel::new("CXB-JKT-3001", "Bandung", 1_850, true);
    let initial_snapshot = parcel.clone();

    println!("Paket awal (Debug): {parcel:?}");
    println!(
        "Tarif awal ({}): Rp{}",
        parcel.tracking_code(),
        parcel.calculate_shipping_fee_idr()
    );

    parcel.reroute_destination("Surabaya");
    parcel.update_measured_weight(2_400);

    println!("Berubah dari snapshot awal? {}", parcel != initial_snapshot);
    println!(
        "Tujuan baru: {}, berat baru: {}g",
        parcel.destination_city(),
        parcel.weight_grams()
    );

    let dispatch_record = parcel.into_dispatch_record();
    println!("Catatan arsip final: {dispatch_record}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan perhitungan tarif memperhitungkan pembulatan berat dan biaya fragile.
     */
    #[test]
    fn parcel_calculates_shipping_fee_with_fragile_surcharge() {
        let regular_parcel = Parcel::new("CXB-JKT-101", "Semarang", 1_500, false);
        let fragile_parcel = Parcel::new("CXB-JKT-102", "Semarang", 1_500, true);

        assert_eq!(regular_parcel.calculate_shipping_fee_idr(), 24_000);
        assert_eq!(fragile_parcel.calculate_shipping_fee_idr(), 32_000);
    }

    /**
     * Memastikan metode `&mut self` mengubah tujuan dan berat serta `PartialEq`
     * mendeteksi perbedaan terhadap salinan awal.
     */
    #[test]
    fn parcel_reroute_and_reweigh_mutate_state() {
        let mut parcel = Parcel::new("CXB-BDG-202", "Jakarta", 900, false);
        let snapshot = parcel.clone();

        parcel.reroute_destination("Yogyakarta");
        parcel.update_measured_weight(2_100);

        assert_ne!(parcel, snapshot);
        assert_eq!(parcel.destination_city(), "Yogyakarta");
        assert_eq!(parcel.weight_grams(), 2_100);

        let record = parcel.into_dispatch_record();
        assert!(record.contains("Yogyakarta"));
        assert!(record.contains("Rp36000"));
    }
}
