/**
 * Batas berat maksimum satu paket reguler CXB Parcels dalam satuan gram (30 kg).
 */
pub const MAX_PARCEL_WEIGHT_GRAMS: u32 = 30_000;

/**
 * Tarif dasar pengiriman per kilogram dalam satuan Rupiah penuh untuk menghindari
 * ketidakpresisian *floating-point* pada transaksi keuangan.
 */
pub const BASE_RATE_PER_KILOGRAM_IDR: u64 = 12_000;

/**
 * Menjumlahkan dua berat paket dalam gram menggunakan aritmetika terperiksa
 * (`checked_add`) agar potensi *integer overflow* terdeteksi sebelum memuat kontainer.
 */
pub fn add_parcel_weights_checked(
    first_parcel_grams: u32,
    second_parcel_grams: u32,
) -> Option<u32> {
    first_parcel_grams.checked_add(second_parcel_grams)
}

/**
 * Mengurangi skor prioritas pengiriman menggunakan `saturating_sub` agar nilainya
 * tertahan di `0` dan tidak pernah mengalami *underflow*.
 */
pub fn apply_delay_penalty_saturating(current_priority_score: u8, penalty_points: u8) -> u8 {
    current_priority_score.saturating_sub(penalty_points)
}

/**
 * Menaikkan penghitung label siklik mesin pemindai gudang menggunakan `wrapping_add`
 * ketika nomor urut 8-bit memang dirancang melingkar dari 255 kembali ke 0.
 */
pub fn next_scanner_sequence_wrapping(current_sequence: u8) -> u8 {
    current_sequence.wrapping_add(1)
}

/**
 * Mengonversi teks berat paket menjadi angka `u32` lalu menyesuaikannya dengan batas
 * maksimum menggunakan pola *shadowing* agar variabel akhir tetap *immutable*.
 */
pub fn parse_and_cap_parcel_weight(raw_weight_text: &str) -> Result<u32, String> {
    let cleaned_weight = raw_weight_text.trim();
    let parsed_weight: u32 = cleaned_weight
        .parse()
        .map_err(|parse_error| format!("Berat tidak valid '{cleaned_weight}': {parse_error}"))?;

    let parsed_weight = parsed_weight.min(MAX_PARCEL_WEIGHT_GRAMS);

    Ok(parsed_weight)
}

/**
 * Menghitung estimasi biaya kirim CXB Parcels dalam Rupiah menggunakan pembulatan
 * ke atas per kilogram serta perkalian terperiksa (`checked_mul`).
 */
pub fn calculate_shipping_fee_idr(parcel_weight_grams: u32) -> Option<u64> {
    if parcel_weight_grams == 0 {
        return Some(0);
    }

    let rounded_kilograms = u64::from(parcel_weight_grams.div_ceil(1_000));

    rounded_kilograms.checked_mul(BASE_RATE_PER_KILOGRAM_IDR)
}

/**
 * Menjalankan demonstrasi Kuliah 08–09 tentang mutabilitas, *shadowing*, konstanta,
 * dan penanganan *integer overflow* pada kalkulasi berat serta tarif paket.
 */
pub fn run_demo() {
    let mut processed_parcel_count: u32 = 0;
    processed_parcel_count += 3;
    println!("Jumlah paket diproses (mutable): {processed_parcel_count}");

    let raw_weight_input = "  2450  ";
    let capped_weight = parse_and_cap_parcel_weight(raw_weight_input).unwrap_or(0);
    let shipping_fee = calculate_shipping_fee_idr(capped_weight).unwrap_or(0);
    println!(
        "Input '{raw_weight_input}' -> berat tervalidasi: {capped_weight}g, tarif: Rp{shipping_fee}"
    );

    let safe_total = add_parcel_weights_checked(15_000, 12_500);
    let overflow_total = add_parcel_weights_checked(u32::MAX, 500);
    println!("checked_add normal: {safe_total:?}, overflow: {overflow_total:?}");

    let adjusted_priority = apply_delay_penalty_saturating(10, 25);
    let wrapped_sequence = next_scanner_sequence_wrapping(255);
    println!(
        "saturating_sub(10, 25): {adjusted_priority}, wrapping_add(255, 1): {wrapped_sequence}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan `checked_add` mengembalikan hasil benar dan mendeteksi *overflow*.
     */
    #[test]
    fn checked_addition_detects_overflow() {
        assert_eq!(add_parcel_weights_checked(1_200, 800), Some(2_000));
        assert_eq!(add_parcel_weights_checked(u32::MAX, 1), None);
    }

    /**
     * Memastikan `saturating_sub` dan `wrapping_add` berperilaku sesuai kontrak.
     */
    #[test]
    fn saturating_and_wrapping_arithmetic_work_as_expected() {
        assert_eq!(apply_delay_penalty_saturating(5, 20), 0);
        assert_eq!(apply_delay_penalty_saturating(50, 15), 35);
        assert_eq!(next_scanner_sequence_wrapping(255), 0);
        assert_eq!(next_scanner_sequence_wrapping(41), 42);
    }

    /**
     * Memastikan parsing berat dengan *shadowing* memangkas nilai berlebih ke batas maksimum.
     */
    #[test]
    fn parse_and_cap_weight_enforces_upper_bound() {
        assert_eq!(parse_and_cap_parcel_weight(" 4500 "), Ok(4_500));
        assert_eq!(
            parse_and_cap_parcel_weight("99000"),
            Ok(MAX_PARCEL_WEIGHT_GRAMS)
        );
        assert!(parse_and_cap_parcel_weight("berat_salah").is_err());
    }

    /**
     * Memastikan tarif dihitung dengan pembulatan kilogram ke atas.
     */
    #[test]
    fn shipping_fee_rounds_up_per_kilogram() {
        assert_eq!(calculate_shipping_fee_idr(0), Some(0));
        assert_eq!(calculate_shipping_fee_idr(1), Some(12_000));
        assert_eq!(calculate_shipping_fee_idr(2_001), Some(36_000));
    }
}
