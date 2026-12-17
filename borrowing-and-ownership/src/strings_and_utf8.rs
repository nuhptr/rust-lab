/**
 * Mengekstrak kode hub tiga huruf dari nomor resi CXB Parcels (misalnya `"CXB-JKT-901"`
 * menghasilkan `Some("JKT")`) tanpa mengalokasikan `String` baru di *heap*.
 */
pub fn extract_hub_code_slice(tracking_code: &str) -> Option<&str> {
    let mut segments = tracking_code.split('-');
    let prefix = segments.next()?;

    if prefix != "CXB" {
        return None;
    }

    let hub_segment = segments.next()?;

    if hub_segment.is_empty() {
        return None;
    }

    Some(hub_segment)
}

/**
 * Mengembalikan pasangan `(jumlah_byte, jumlah_karakter_unicode)` untuk label paket
 * guna memperlihatkan perbedaan panjang byte UTF-8 dan jumlah karakter asli.
 */
pub fn measure_utf8_label(parcel_label: &str) -> (usize, usize) {
    let byte_length = parcel_label.len();
    let unicode_char_count = parcel_label.chars().count();

    (byte_length, unicode_char_count)
}

/**
 * Memotong label paket secara aman berdasarkan batas jumlah karakter Unicode
 * agar tidak pernah membelah karakter UTF-8 multi-byte (seperti emoji atau aksen).
 */
pub fn truncate_label_safely(parcel_label: &str, max_characters: usize) -> &str {
    match parcel_label.char_indices().nth(max_characters) {
        Some((byte_boundary, _character)) => &parcel_label[..byte_boundary],
        None => parcel_label,
    }
}

/**
 * Menyusun label cetak paket dimiliki (`String`) dari komponen potongan teks (`&str`)
 * termasuk ikon status UTF-8 untuk printer termal gudang CXB Parcels.
 */
pub fn build_thermal_label(tracking_code: &str, recipient_name: &str, is_fragile: bool) -> String {
    let badge_symbol = if is_fragile {
        "⚠️ PECAH BELAH"
    } else {
        "📦 REGULER"
    };

    format!("{badge_symbol} | {tracking_code} | Penerima: {recipient_name}")
}

/**
 * Menjalankan demonstrasi Kuliah 19–20 mengenai `String`, `&str`, ekstraksi *slice*
 * tanpa alokasi tambahan, dan pemrosesan teks UTF-8 multi-byte yang aman.
 */
pub fn run_demo() {
    let owned_tracking_code = String::from("CXB-SBY-7741");
    let hub_slice = extract_hub_code_slice(&owned_tracking_code);
    println!("Resi '{owned_tracking_code}' -> potongan hub (&str): {hub_slice:?}");

    let thermal_label =
        build_thermal_label(&owned_tracking_code, "Siti Rahma — Café Nusantara", true);
    let (byte_count, char_count) = measure_utf8_label(&thermal_label);
    let short_preview = truncate_label_safely(&thermal_label, 18);

    println!("Label UTF-8 lengkap: {thermal_label}");
    println!("Panjang UTF-8 -> {byte_count} byte vs {char_count} karakter Unicode");
    println!("Pratinjau aman 18 karakter: {short_preview}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan ekstraksi *slice* hub berhasil untuk format valid dan menolak format salah.
     */
    #[test]
    fn extract_hub_code_slice_validates_prefix() {
        assert_eq!(extract_hub_code_slice("CXB-JKT-001"), Some("JKT"));
        assert_eq!(extract_hub_code_slice("OTH-JKT-001"), None);
        assert_eq!(extract_hub_code_slice("CXB--001"), None);
    }

    /**
     * Memastikan teks dengan emoji dan karakter beraksen memiliki jumlah byte lebih besar
     * daripada jumlah karakter Unicode, serta pemotongan aman tidak memicu *panic*.
     */
    #[test]
    fn utf8_measurement_and_safe_truncation_handle_multibyte_chars() {
        let parcel_label = "📦 Paket Café";
        let (byte_count, char_count) = measure_utf8_label(parcel_label);

        assert!(byte_count > char_count);
        assert_eq!(char_count, 12);
        assert_eq!(truncate_label_safely(parcel_label, 7), "📦 Paket");
        assert_eq!(truncate_label_safely(parcel_label, 50), parcel_label);
    }

    /**
     * Memastikan pembuatan label termal menyertakan ikon status yang tepat.
     */
    #[test]
    fn build_thermal_label_includes_expected_badge() {
        let regular_label = build_thermal_label("CXB-BDG-101", "Budi", false);
        let fragile_label = build_thermal_label("CXB-BDG-102", "Ani", true);

        assert!(regular_label.starts_with("📦 REGULER"));
        assert!(fragile_label.starts_with("⚠️ PECAH BELAH"));
    }
}
