/**
 * Mengambil nomor resi paket secara aman dari daftar manifest menggunakan indeks.
 * Mendemonstrasikan pencegahan *out-of-bounds memory access* khas Rust dengan
 * mengembalikan `Option<&str>` alih-alih membaca memori liar atau memicu *panic*.
 */
pub fn lookup_tracking_code<'manifest>(
    manifest_codes: &'manifest [&'manifest str],
    slot_index: usize,
) -> Option<&'manifest str> {
    manifest_codes.get(slot_index).copied()
}

/**
 * Menghitung ringkasan kapasitas memori tumpukan (*stack*) yang dipakai oleh
 * struktur primitif manifest CXB Parcels untuk memvisualisasikan *zero-cost abstraction*
 * dan ukuran tipe yang deterministik pada waktu kompilasi.
 */
pub fn inspect_primitive_sizes() -> (usize, usize, usize) {
    let parcel_weight_size = std::mem::size_of::<u32>();
    let shipping_fee_size = std::mem::size_of::<u64>();
    let fragile_flag_size = std::mem::size_of::<bool>();

    (parcel_weight_size, shipping_fee_size, fragile_flag_size)
}

/**
 * Mengembalikan nama tahap kompilasi Rust beserta perannya dalam menjamin
 * keamanan memori dan kualitas biner layanan CXB Parcels.
 */
pub fn compiler_pipeline_stages() -> [&'static str; 4] {
    [
        "1. Parsing -> AST (validasi sintaks sumber Rust)",
        "2. HIR (penyederhanaan sintaks dan inferensi tipe)",
        "3. MIR (verifikasi Borrow Checker & keamanan memori)",
        "4. LLVM IR -> Machine Code (optimasi biner tanpa GC)",
    ]
}

/**
 * Menjalankan demonstrasi Kuliah 01–07 mengenai keamanan memori, ukuran tipe
 * deterministik, dan alur kerja kompiler Rust.
 */
pub fn run_demo() {
    let manifest_codes = ["CXB-JKT-1001", "CXB-BDG-1002", "CXB-SBY-1003"];
    let valid_parcel = lookup_tracking_code(&manifest_codes, 1);
    let missing_parcel = lookup_tracking_code(&manifest_codes, 99);

    println!("Lookup indeks 1 (valid): {valid_parcel:?}");
    println!("Lookup indeks 99 (aman tanpa crash): {missing_parcel:?}");

    let (weight_bytes, fee_bytes, flag_bytes) = inspect_primitive_sizes();
    println!(
        "Ukuran tipe memori -> u32: {weight_bytes} byte, u64: {fee_bytes} byte, bool: {flag_bytes} byte"
    );

    println!("Tahapan pipeline kompiler rustc:");

    for stage_description in compiler_pipeline_stages() {
        println!("  - {stage_description}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan pencarian indeks manifest yang valid mengembalikan resi yang sesuai
     * dan indeks di luar batas mengembalikan `None` dengan aman.
     */
    #[test]
    fn lookup_tracking_code_handles_bounds_safely() {
        let manifest_codes = ["CXB-JKT-1001", "CXB-SUB-2002"];

        assert_eq!(
            lookup_tracking_code(&manifest_codes, 0),
            Some("CXB-JKT-1001")
        );
        assert_eq!(lookup_tracking_code(&manifest_codes, 5), None);
    }

    /**
     * Memastikan ukuran primitif memori sesuai spesifikasi tipe tetap Rust.
     */
    #[test]
    fn inspect_primitive_sizes_matches_spec() {
        assert_eq!(inspect_primitive_sizes(), (4, 8, 1));
    }

    /**
     * Memastikan seluruh empat tahapan pipeline kompiler tercatat lengkap.
     */
    #[test]
    fn compiler_pipeline_has_four_stages() {
        let stages = compiler_pipeline_stages();

        assert_eq!(stages.len(), 4);
        assert!(stages[2].contains("Borrow Checker"));
    }
}
