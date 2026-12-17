/**
 * Menentukan kategori armada pengiriman menggunakan `if` sebagai ekspresi yang
 * langsung menghasilkan nilai tanpa memerlukan variabel mutable sementara.
 */
pub fn classify_delivery_fleet(parcel_weight_grams: u32) -> &'static str {
    if parcel_weight_grams <= 5_000 {
        "Motor Kurir Ekspres"
    } else if parcel_weight_grams <= 20_000 {
        "Mobil Van Kota"
    } else {
        "Truk Kargo Regional"
    }
}

/**
 * Memetakan kode zona tujuan CXB Parcels ke nama hub distribusi menggunakan
 * ekspresi `match` yang *exhaustive* agar seluruh kemungkinan kode tertangani.
 */
pub fn route_hub_by_zone_code(zone_code: &str) -> &'static str {
    match zone_code {
        "JKT" | "BKS" | "TGR" => "Hub Jabodetabek",
        "BDG" | "SMG" => "Hub Jawa Tengah & Barat",
        "SBY" | "MLG" => "Hub Jawa Timur",
        "DPS" | "MKS" => "Hub Indonesia Timur",
        _ => "Hub Nasional Transit",
    }
}

/**
 * Mensimulasikan percobaan koneksi ke gerbang pemindai barcode gudang menggunakan
 * `loop` yang mengembalikan nilai melalui `break`.
 */
pub fn connect_scanner_with_retries(
    success_on_attempt: u32,
    max_attempts: u32,
) -> Result<u32, &'static str> {
    let mut attempt_number = 0_u32;

    loop {
        attempt_number += 1;

        if attempt_number == success_on_attempt && attempt_number <= max_attempts {
            break Ok(attempt_number);
        }

        if attempt_number >= max_attempts {
            break Err("Batas percobaan koneksi pemindai tercapai");
        }
    }
}

/**
 * Memuat paket satu per satu ke dalam kontainer menggunakan perulangan `while`
 * selama kapasitas tersisa masih mencukupi untuk paket berikutnya.
 */
pub fn load_parcels_until_full(
    parcel_weights_grams: &[u32],
    container_capacity_grams: u32,
) -> (usize, u32) {
    let mut loaded_count = 0_usize;
    let mut total_loaded_grams = 0_u32;

    while loaded_count < parcel_weights_grams.len() {
        let next_parcel_grams = parcel_weights_grams[loaded_count];

        if total_loaded_grams + next_parcel_grams > container_capacity_grams {
            break;
        }

        total_loaded_grams += next_parcel_grams;
        loaded_count += 1;
    }

    (loaded_count, total_loaded_grams)
}

/**
 * Menghitung jumlah paket prioritas (berat di bawah 2 kg) dalam satu batch menggunakan
 * perulangan `for` yang aman dari kesalahan indeks.
 */
pub fn count_express_parcels(parcel_weights_grams: &[u32]) -> usize {
    let mut express_count = 0_usize;

    for &parcel_weight in parcel_weights_grams {
        if parcel_weight <= 2_000 {
            express_count += 1;
        }
    }

    express_count
}

/**
 * Menjalankan demonstrasi Kuliah 10 untuk ekspresi `if`, pencocokan pola `match`,
 * `loop` bernilai balik, `while`, dan iterasi `for`.
 */
pub fn run_demo() {
    let sample_weight = 7_500;
    let assigned_fleet = classify_delivery_fleet(sample_weight);
    let destination_hub = route_hub_by_zone_code("SBY");
    println!("Paket {sample_weight}g -> armada: {assigned_fleet}, hub: {destination_hub}");

    let retry_outcome = connect_scanner_with_retries(2, 4);
    println!("Simulasi retry pemindai (sukses di percobaan ke-2): {retry_outcome:?}");

    let batch_weights = [1_200, 1_800, 3_500, 900, 4_200];
    let (loaded_count, total_grams) = load_parcels_until_full(&batch_weights, 6_500);
    let express_count = count_express_parcels(&batch_weights);
    println!(
        "Kontainer 6500g memuat {loaded_count} paket (total {total_grams}g); paket ekspres: {express_count}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan klasifikasi armada mengikuti batas berat paket dengan tepat.
     */
    #[test]
    fn classify_delivery_fleet_selects_correct_vehicle() {
        assert_eq!(classify_delivery_fleet(2_000), "Motor Kurir Ekspres");
        assert_eq!(classify_delivery_fleet(12_000), "Mobil Van Kota");
        assert_eq!(classify_delivery_fleet(25_000), "Truk Kargo Regional");
    }

    /**
     * Memastikan pencocokan pola zona mengarahkan paket ke hub yang benar.
     */
    #[test]
    fn route_hub_by_zone_code_maps_known_and_unknown_zones() {
        assert_eq!(route_hub_by_zone_code("JKT"), "Hub Jabodetabek");
        assert_eq!(route_hub_by_zone_code("DPS"), "Hub Indonesia Timur");
        assert_eq!(route_hub_by_zone_code("PDG"), "Hub Nasional Transit");
    }

    /**
     * Memastikan `loop` bernilai balik menangani skenario sukses maupun gagal.
     */
    #[test]
    fn connect_scanner_with_retries_returns_attempt_or_error() {
        assert_eq!(connect_scanner_with_retries(3, 5), Ok(3));
        assert!(connect_scanner_with_retries(6, 3).is_err());
    }

    /**
     * Memastikan pemuatan kontainer berhenti sebelum melebihi kapasitas dan
     * penghitungan paket ekspres akurat.
     */
    #[test]
    fn container_loading_and_express_counting_work() {
        let batch_weights = [1_500, 2_000, 4_000, 800];

        assert_eq!(load_parcels_until_full(&batch_weights, 5_000), (2, 3_500));
        assert_eq!(count_express_parcels(&batch_weights), 3);
    }
}
