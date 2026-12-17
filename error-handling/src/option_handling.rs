/**
 * Representasi catatan paket di manifes CXB Parcels yang mungkin
 * belum atau sudah ditempatkan pada slot loker otomatis.
 */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParcelRecord {
    pub tracking_code: String,
    pub recipient_name: String,
    pub locker_slot: Option<String>,
    pub weight_grams: u32,
}

impl ParcelRecord {
    /**
     * Membuat catatan paket baru untuk dimasukkan ke dalam manifes harian
     * pusat sortir CXB Parcels.
     */
    pub fn new(
        tracking_code: &str,
        recipient_name: &str,
        locker_slot: Option<&str>,
        weight_grams: u32,
    ) -> Self {
        Self {
            tracking_code: tracking_code.to_string(),
            recipient_name: recipient_name.to_string(),
            locker_slot: locker_slot.map(str::to_string),
            weight_grams,
        }
    }
}

/**
 * Mencari paket berdasarkan kode resi di dalam irisan manifes depot.
 * Mengembalikan `Option` agar pemanggil wajib menangani skenario resi tidak ditemukan.
 */
pub fn find_parcel_by_tracking<'record>(
    manifest: &'record [ParcelRecord],
    target_code: &str,
) -> Option<&'record ParcelRecord> {
    manifest
        .iter()
        .find(|parcel| parcel.tracking_code == target_code)
}

/**
 * Mengekstrak nama zona dari format kode slot loker `"ZONA:NOMOR"`
 * (contoh: `"ZONE-A:04"` menghasilkan `Some("ZONE-A")`).
 */
pub fn extract_locker_zone(locker_slot: &str) -> Option<&str> {
    let (zone_name, slot_number) = locker_slot.split_once(':')?;

    if zone_name.is_empty() || slot_number.is_empty() {
        return None;
    }

    Some(zone_name)
}

/**
 * Menentukan instruksi lokasi pengambilan paket bagi penerima dengan merangkai
 * kombinator `and_then`, `map`, dan `unwrap_or_else` tanpa risiko panic.
 */
pub fn resolve_pickup_instruction(manifest: &[ParcelRecord], target_code: &str) -> String {
    find_parcel_by_tracking(manifest, target_code)
        .and_then(|parcel| parcel.locker_slot.as_deref())
        .and_then(extract_locker_zone)
        .map(|zone_name| format!("Ambil mandiri di loker {zone_name}"))
        .unwrap_or_else(|| format!("Resi {target_code}: silakan ambil di Meja Layanan Depot CXB"))
}

/**
 * Menjalankan demonstrasi Kuliah 25 tentang `Option<T>` dan kombinator fungsional
 * pada skenario pencarian loker CXB Parcels.
 */
pub fn run() {
    let manifest = vec![
        ParcelRecord::new("CXB-101", "Raka Pratama", Some("ZONE-A:04"), 1_250),
        ParcelRecord::new("CXB-102", "Sinta Dewi", None, 4_800),
        ParcelRecord::new("CXB-103", "Budi Santoso", Some("INVALID-FORMAT"), 900),
    ];

    let sample_codes = ["CXB-101", "CXB-102", "CXB-103", "CXB-999"];

    for tracking_code in sample_codes {
        let instruction = resolve_pickup_instruction(&manifest, tracking_code);
        println!("  [{tracking_code}] -> {instruction}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan paket dengan format loker valid diarahkan ke zona loker yang benar.
     */
    #[test]
    fn resolves_valid_locker_zone() {
        let manifest = vec![ParcelRecord::new(
            "CXB-101",
            "Raka Pratama",
            Some("ZONE-B:12"),
            1_500,
        )];

        let instruction = resolve_pickup_instruction(&manifest, "CXB-101");

        assert_eq!(instruction, "Ambil mandiri di loker ZONE-B");
    }

    /**
     * Memastikan paket tanpa loker atau resi tidak ditemukan jatuh ke fallback meja layanan.
     */
    #[test]
    fn falls_back_to_service_desk_when_missing() {
        let manifest = vec![ParcelRecord::new("CXB-102", "Sinta Dewi", None, 3_000)];

        let no_locker_instruction = resolve_pickup_instruction(&manifest, "CXB-102");
        let missing_code_instruction = resolve_pickup_instruction(&manifest, "CXB-404");

        assert!(no_locker_instruction.contains("Meja Layanan Depot CXB"));
        assert!(missing_code_instruction.contains("CXB-404"));
    }

    /**
     * Memastikan format loker tanpa pemisah titik dua atau kosong menghasilkan `None`.
     */
    #[test]
    fn rejects_malformed_locker_slot() {
        assert_eq!(extract_locker_zone("ZONE-C:09"), Some("ZONE-C"));
        assert_eq!(extract_locker_zone("ZONE-C"), None);
        assert_eq!(extract_locker_zone(":09"), None);
        assert_eq!(extract_locker_zone("ZONE-C:"), None);
    }
}
