use std::mem::size_of;

/**
 * Mengembalikan ringkasan ukuran memori (dalam byte) untuk tipe data skalar
 * utama Rust: `bool`, `char`, `i32`, `u64`, `f64`, `usize`, dan unit `()`.
 */
pub fn inspect_scalar_byte_sizes() -> (usize, usize, usize, usize, usize, usize, usize) {
    (
        size_of::<bool>(),
        size_of::<char>(),
        size_of::<i32>(),
        size_of::<u64>(),
        size_of::<f64>(),
        size_of::<usize>(),
        size_of::<()>(),
    )
}

/**
 * Menentukan apakah sebuah paket perlu penanganan rantai dingin (*cold chain*)
 * berdasarkan suhu ruang target (`i8`, dapat negatif) dan status barang mudah rusak (`bool`).
 */
pub fn requires_cold_chain_handling(target_celsius: i8, is_perishable: bool) -> bool {
    is_perishable && target_celsius <= 4
}

/**
 * Mengembalikan simbol prioritas Unicode (`char`, 4-byte Unicode Scalar Value)
 * untuk dicetak pada stiker sortir CXB Parcels berdasarkan kode tingkat layanan.
 */
pub fn resolve_priority_badge(service_code: char) -> char {
    match service_code {
        'E' => '⚡',
        'F' => '🧊',
        'S' => '📦',
        _ => '?',
    }
}

/**
 * Menghitung berat volumetrik paket (kilogram) menggunakan `f64` dari tuple
 * dimensi `(panjang_cm, lebar_cm, tinggi_cm)` melalui *destructuring*.
 */
pub fn calculate_volumetric_kilograms(dimensions_cm: (f64, f64, f64)) -> f64 {
    let (length_cm, width_cm, height_cm) = dimensions_cm;
    let cubic_centimeters = length_cm * width_cm * height_cm;

    cubic_centimeters / 5_000.0
}

/**
 * Membangun ringkasan paket dalam bentuk tuple `(berat_gram, berat_volumetrik_kg, rantai_dingin, lencana)`
 * untuk mendemonstrasikan pengelompokan nilai bertipe heterogen di stack.
 */
pub fn build_parcel_profile_tuple(
    weight_grams: u32,
    dimensions_cm: (f64, f64, f64),
    target_celsius: i8,
    is_perishable: bool,
    service_code: char,
) -> (u32, f64, bool, char) {
    let volumetric_kilograms = calculate_volumetric_kilograms(dimensions_cm);
    let needs_cold_chain = requires_cold_chain_handling(target_celsius, is_perishable);
    let priority_badge = resolve_priority_badge(service_code);

    (
        weight_grams,
        volumetric_kilograms,
        needs_cold_chain,
        priority_badge,
    )
}

/**
 * Mengambil tarif dasar zona pengiriman dari fixed-size array `[u32; 5]` di stack
 * menggunakan `.get()` agar indeks di luar batas tidak pernah menyebabkan *panic*.
 */
pub fn lookup_zone_base_tariff(zone_tariffs: &[u32; 5], zone_index: usize) -> Option<u32> {
    zone_tariffs.get(zone_index).copied()
}

/**
 * Mengonversi berat paket dari `u32` (gram) ke `u16` secara aman menggunakan `TryFrom`
 * agar nilai yang melebihi kapasitas `u16::MAX` (65.535g) ditolak alih-alih terpotong diam-diam
 * seperti pada casting `as`.
 */
pub fn convert_weight_to_small_scale(weight_grams: u32) -> Result<u16, String> {
    u16::try_from(weight_grams).map_err(|_conversion_error| {
        format!(
            "Berat {weight_grams}g melebihi kapasitas timbangan kecil ({}g)",
            u16::MAX
        )
    })
}

/**
 * Mengonversi berat paket `u32` ke `u64` tanpa kehilangan presisi menggunakan `From`.
 */
pub fn widen_weight_lossless(weight_grams: u32) -> u64 {
    u64::from(weight_grams)
}

/**
 * Menjalankan demonstrasi tipe data lengkap Rust: tipe skalar (`i8..i128`, `u8..u128`,
 * `f32`/`f64`, `bool`, `char`, `()`), tipe majemuk (tuple & fixed-size array),
 * serta konversi aman `From` dan `TryFrom`.
 */
pub fn run_demo() {
    let (bool_bytes, char_bytes, i32_bytes, u64_bytes, f64_bytes, usize_bytes, unit_bytes) =
        inspect_scalar_byte_sizes();
    println!(
        "Ukuran skalar (byte) -> bool: {bool_bytes}, char: {char_bytes}, i32: {i32_bytes}, u64: {u64_bytes}, f64: {f64_bytes}, usize: {usize_bytes}, (): {unit_bytes}"
    );

    let parcel_profile = build_parcel_profile_tuple(4_200, (40.0, 30.0, 25.0), -2, true, 'F');
    println!(
        "Profil tuple paket -> berat: {}g, volumetrik: {:.1}kg, cold-chain: {}, lencana: {}",
        parcel_profile.0, parcel_profile.1, parcel_profile.2, parcel_profile.3
    );

    let zone_tariffs_idr: [u32; 5] = [10_000, 14_000, 18_000, 24_000, 32_000];
    println!(
        "Tarif array zona 2: {:?}, zona 9 (aman): {:?}",
        lookup_zone_base_tariff(&zone_tariffs_idr, 2),
        lookup_zone_base_tariff(&zone_tariffs_idr, 9)
    );

    let valid_scale = convert_weight_to_small_scale(12_500);
    let oversized_scale = convert_weight_to_small_scale(70_000);
    let widened_weight = widen_weight_lossless(12_500);
    println!(
        "TryFrom valid: {valid_scale:?}, TryFrom meluap: {oversized_scale:?}, From u64: {widened_weight}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan ukuran memori tipe skalar utama sesuai spesifikasi bahasa Rust.
     */
    #[test]
    fn scalar_byte_sizes_match_rust_specification() {
        let (bool_bytes, char_bytes, i32_bytes, u64_bytes, f64_bytes, usize_bytes, unit_bytes) =
            inspect_scalar_byte_sizes();

        assert_eq!(bool_bytes, 1);
        assert_eq!(char_bytes, 4);
        assert_eq!(i32_bytes, 4);
        assert_eq!(u64_bytes, 8);
        assert_eq!(f64_bytes, 8);
        assert!(usize_bytes == 4 || usize_bytes == 8);
        assert_eq!(unit_bytes, 0);
    }

    /**
     * Memastikan logika `bool`, `i8` bertanda negatif, dan `char` Unicode bekerja akurat.
     */
    #[test]
    fn boolean_signed_temperature_and_unicode_char_work() {
        assert!(requires_cold_chain_handling(-5, true));
        assert!(requires_cold_chain_handling(4, true));
        assert!(!requires_cold_chain_handling(10, true));
        assert!(!requires_cold_chain_handling(-5, false));

        assert_eq!(resolve_priority_badge('E'), '⚡');
        assert_eq!(resolve_priority_badge('F'), '🧊');
        assert_eq!(resolve_priority_badge('S'), '📦');
        assert_eq!(resolve_priority_badge('X'), '?');
    }

    /**
     * Memastikan tuple dan fixed-size array mengembalikan data dan batas indeks secara aman.
     */
    #[test]
    fn tuple_profile_and_fixed_array_lookup_work_safely() {
        let profile = build_parcel_profile_tuple(2_500, (50.0, 20.0, 10.0), 2, true, 'E');
        assert_eq!(profile.0, 2_500);
        assert!((profile.1 - 2.0).abs() < f64::EPSILON);
        assert!(profile.2);
        assert_eq!(profile.3, '⚡');

        let zone_tariffs: [u32; 5] = [10_000, 14_000, 18_000, 24_000, 32_000];
        assert_eq!(lookup_zone_base_tariff(&zone_tariffs, 0), Some(10_000));
        assert_eq!(lookup_zone_base_tariff(&zone_tariffs, 4), Some(32_000));
        assert_eq!(lookup_zone_base_tariff(&zone_tariffs, 5), None);
    }

    /**
     * Memastikan `TryFrom` menolak nilai yang melebihi kapasitas `u16` tanpa truncation diam-diam.
     */
    #[test]
    fn safe_conversions_preserve_values_and_reject_overflow() {
        assert_eq!(convert_weight_to_small_scale(5_000), Ok(5_000));
        assert!(convert_weight_to_small_scale(70_000).is_err());
        assert_eq!(widen_weight_lossless(5_000), 5_000_u64);
    }
}
