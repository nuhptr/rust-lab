use std::collections::HashMap;

/**
 * Representasi satu baris paket pada manifes keberangkatan CXB Parcels.
 */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestEntry {
    pub tracking_code: String,
    pub hub_code: String,
    pub weight_grams: u32,
}

impl ManifestEntry {
    /**
     * Membuat entri manifes baru untuk dikirim ke hub regional tertentu.
     */
    pub fn new(tracking_code: &str, hub_code: &str, weight_grams: u32) -> Self {
        Self {
            tracking_code: tracking_code.to_string(),
            hub_code: hub_code.to_string(),
            weight_grams,
        }
    }
}

/**
 * Membangun daftar manifes awal menggunakan `Vec<ManifestEntry>` dan menambahkan
 * paket susulan secara dinamis untuk menunjukkan pertumbuhan koleksi di heap.
 */
pub fn build_daily_manifest() -> Vec<ManifestEntry> {
    let mut manifest = vec![
        ManifestEntry::new("CXB-201", "JKT", 1_400),
        ManifestEntry::new("CXB-202", "SUB", 3_200),
        ManifestEntry::new("CXB-203", "JKT", 850),
        ManifestEntry::new("CXB-204", "BDG", 2_100),
    ];

    manifest.push(ManifestEntry::new("CXB-205", "SUB", 1_950));

    manifest
}

/**
 * Menghitung jumlah paket per kode hub menggunakan `HashMap::entry().or_insert()`
 * agar setiap kunci cukup dicari satu kali di tabel hash.
 */
pub fn count_parcels_per_hub(manifest: &[ManifestEntry]) -> HashMap<String, usize> {
    let mut hub_inventory: HashMap<String, usize> = HashMap::new();

    for entry in manifest {
        let parcel_count = hub_inventory.entry(entry.hub_code.clone()).or_insert(0);
        *parcel_count += 1;
    }

    hub_inventory
}

/**
 * Menjumlahkan total berat paket (gram) untuk setiap hub menggunakan kombinasi
 * `entry().and_modify().or_insert()`.
 */
pub fn sum_weight_per_hub(manifest: &[ManifestEntry]) -> HashMap<String, u32> {
    let mut hub_weights: HashMap<String, u32> = HashMap::new();

    for entry in manifest {
        hub_weights
            .entry(entry.hub_code.clone())
            .and_modify(|total_grams| *total_grams += entry.weight_grams)
            .or_insert(entry.weight_grams);
    }

    hub_weights
}

/**
 * Menjalankan demonstrasi Kuliah 29–30 mengenai pengelolaan manifes `Vec`
 * dan agregasi inventaris hub dengan `HashMap` + `Entry` API.
 */
pub fn run() {
    let manifest = build_daily_manifest();
    let parcel_counts = count_parcels_per_hub(&manifest);
    let hub_weights = sum_weight_per_hub(&manifest);

    println!("  Total paket di manifes: {}", manifest.len());

    if let Some(first_parcel) = manifest.first() {
        println!(
            "  Paket pertama (akses aman): {} -> Hub {}",
            first_parcel.tracking_code, first_parcel.hub_code
        );
    }

    let mut sorted_hubs: Vec<&String> = parcel_counts.keys().collect();
    sorted_hubs.sort();

    for hub_code in sorted_hubs {
        let count = parcel_counts.get(hub_code).copied().unwrap_or(0);
        let total_grams = hub_weights.get(hub_code).copied().unwrap_or(0);
        println!("  Hub {hub_code}: {count} paket (total {total_grams}g)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan perhitungan jumlah paket dan total berat per hub akurat.
     */
    #[test]
    fn aggregates_parcel_counts_and_weights_per_hub() {
        let manifest = build_daily_manifest();
        let parcel_counts = count_parcels_per_hub(&manifest);
        let hub_weights = sum_weight_per_hub(&manifest);

        assert_eq!(parcel_counts.get("JKT"), Some(&2));
        assert_eq!(parcel_counts.get("SUB"), Some(&2));
        assert_eq!(parcel_counts.get("BDG"), Some(&1));

        assert_eq!(hub_weights.get("JKT"), Some(&2_250));
        assert_eq!(hub_weights.get("SUB"), Some(&5_150));
        assert_eq!(hub_weights.get("BDG"), Some(&2_100));
    }

    /**
     * Memastikan manifes kosong menghasilkan peta inventaris kosong tanpa panic.
     */
    #[test]
    fn handles_empty_manifest_gracefully() {
        let empty_manifest: Vec<ManifestEntry> = Vec::new();

        assert!(count_parcels_per_hub(&empty_manifest).is_empty());
        assert!(sum_weight_per_hub(&empty_manifest).is_empty());
    }
}
