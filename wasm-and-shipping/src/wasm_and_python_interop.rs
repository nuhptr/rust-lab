/**
Merepresentasikan konfigurasi paket pengiriman yang dikirimkan ke kalkulator tarif
berformat ABI-friendly agar siap diekspor ke WebAssembly (`wasm-bindgen`) atau Python (`PyO3`).
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShippingQuoteInput {
    pub actual_weight_grams: u32,
    pub length_cm: u32,
    pub width_cm: u32,
    pub height_cm: u32,
    pub distance_km: u32,
    pub is_express_service: bool,
}

/**
Merepresentasikan karakteristik beban kerja sistem untuk membantu tim menentukan
apakah Rust merupakan pilihan bahasa yang paling tepat.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkloadProfile {
    pub requires_predictable_low_latency: bool,
    pub memory_constrained_environment: bool,
    pub needs_wasm_or_native_extension: bool,
    pub rapid_crud_prototype_priority: bool,
}

/**
Merepresentasikan hasil rekomendasi pemilihan bahasa beserta alasannya.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageRecommendation {
    pub recommended_language: &'static str,
    pub rationale: &'static str,
}

/**
Menghitung berat volumetrik paket dalam satuan gram menggunakan rumus standar kargo
`(panjang * lebar * tinggi / 6000) * 1000` dengan pembulatan ke atas.
*/
#[unsafe(no_mangle)]
pub extern "C" fn calculate_volumetric_weight_grams(
    length_cm: u32,
    width_cm: u32,
    height_cm: u32,
) -> u32 {
    let volume_cubic_cm = u64::from(length_cm) * u64::from(width_cm) * u64::from(height_cm);
    let volumetric_grams = (volume_cubic_cm * 1_000).div_ceil(6_000);

    volumetric_grams as u32
}

/**
Menghitung estimasi ongkos kirim dalam Rupiah dengan ABI C datar (`extern "C"`)
sehingga dapat langsung dipanggil dari WebAssembly, Python (`ctypes`/PyO3), maupun C.
*/
#[unsafe(no_mangle)]
pub extern "C" fn calculate_shipping_fee_rupiah(
    actual_weight_grams: u32,
    volumetric_weight_grams: u32,
    distance_km: u32,
    is_express_service: bool,
) -> u64 {
    let chargeable_weight_grams = actual_weight_grams.max(volumetric_weight_grams);
    let chargeable_kilograms = u64::from(chargeable_weight_grams).div_ceil(1_000).max(1);
    let base_rate_per_kg: u64 = 9_000;
    let distance_surcharge = u64::from(distance_km) * 35;
    let subtotal_rupiah = (chargeable_kilograms * base_rate_per_kg) + distance_surcharge;

    if is_express_service {
        (subtotal_rupiah * 3) / 2
    } else {
        subtotal_rupiah
    }
}

/**
Menghitung estimasi ongkos kirim lengkap dari struct domain `ShippingQuoteInput`
dengan menggabungkan kalkulasi berat volumetrik dan tarif pengiriman.
*/
pub fn quote_parcel_shipping_rupiah(quote_input: ShippingQuoteInput) -> u64 {
    let volumetric_weight_grams = calculate_volumetric_weight_grams(
        quote_input.length_cm,
        quote_input.width_cm,
        quote_input.height_cm,
    );

    calculate_shipping_fee_rupiah(
        quote_input.actual_weight_grams,
        volumetric_weight_grams,
        quote_input.distance_km,
        quote_input.is_express_service,
    )
}

/**
Memberikan rekomendasi pemilihan bahasa pemrograman berdasarkan profil beban kerja
layanan CXB Parcels (Lecture 68: When to Choose Rust).
*/
pub fn recommend_implementation_language(profile: WorkloadProfile) -> LanguageRecommendation {
    if profile.needs_wasm_or_native_extension {
        return LanguageRecommendation {
            recommended_language: "Rust",
            rationale: "Ideal untuk modul WebAssembly tanpa runtime GC atau ekstensi native Python (PyO3/Maturin).",
        };
    }

    if profile.requires_predictable_low_latency || profile.memory_constrained_environment {
        return LanguageRecommendation {
            recommended_language: "Rust",
            rationale: "Menawarkan latensi deterministik tanpa jeda garbage collector dan jejak memori minimal.",
        };
    }

    if profile.rapid_crud_prototype_priority {
        return LanguageRecommendation {
            recommended_language: "Go atau TypeScript",
            rationale: "Lebih cepat untuk iterasi CRUD standar saat kebutuhan optimasi memori tidak ekstrem.",
        };
    }

    LanguageRecommendation {
        recommended_language: "Rust atau Go",
        rationale: "Keduanya solid untuk backend produksi; pilih sesuai kesiapan tim dan kebutuhan performa.",
    }
}

/**
Mengembalikan daftar praktik terbaik pengemasan biner produksi dan container Docker
untuk layanan CXB Parcels (Lecture 65).
*/
pub fn release_shipping_checklist() -> [&'static str; 4] {
    [
        "Kompilasi produksi dengan `cargo build --release` (opt-level = 3, lto = \"thin\")",
        "Aktifkan `strip = \"symbols\"` di `[profile.release]` untuk mengecilkan ukuran biner",
        "Gunakan multi-stage Dockerfile dengan runtime image minimal (`distroless` / `scratch`)",
        "Kompilasi modul browser ke target `wasm32-unknown-unknown` dengan `wasm-bindgen`",
    ]
}

/**
Menjalankan demo Lectures 65–68: kalkulator tarif siap-WASM/PyO3, checklist rilis
container, serta panduan pemilihan bahasa untuk berbagai skenario sistem.
*/
pub fn run_demo() {
    let express_parcel = ShippingQuoteInput {
        actual_weight_grams: 1_800,
        length_cm: 35,
        width_cm: 25,
        height_cm: 20,
        distance_km: 150,
        is_express_service: true,
    };

    let volumetric_grams = calculate_volumetric_weight_grams(
        express_parcel.length_cm,
        express_parcel.width_cm,
        express_parcel.height_cm,
    );
    let quoted_fee = quote_parcel_shipping_rupiah(express_parcel);

    println!(
        "  [WASM/PyO3 calc] Berat aktual: {}g, volumetrik: {}g -> Tarif ekspres: Rp{}",
        express_parcel.actual_weight_grams, volumetric_grams, quoted_fee
    );

    println!("  [shipping checklist] Praktik rilis biner & container:");

    for checklist_item in release_shipping_checklist() {
        println!("    - {checklist_item}");
    }

    let wasm_profile = WorkloadProfile {
        requires_predictable_low_latency: true,
        memory_constrained_environment: true,
        needs_wasm_or_native_extension: true,
        rapid_crud_prototype_priority: false,
    };
    let crud_profile = WorkloadProfile {
        requires_predictable_low_latency: false,
        memory_constrained_environment: false,
        needs_wasm_or_native_extension: false,
        rapid_crud_prototype_priority: true,
    };

    let wasm_decision = recommend_implementation_language(wasm_profile);
    let crud_decision = recommend_implementation_language(crud_profile);

    println!(
        "  [decision: engine WASM/PyO3] {} — {}",
        wasm_decision.recommended_language, wasm_decision.rationale
    );
    println!(
        "  [decision: dashboard CRUD]   {} — {}",
        crud_decision.recommended_language, crud_decision.rationale
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_volumetric_weight_grams() {
        let volumetric_weight = calculate_volumetric_weight_grams(30, 20, 20);

        assert_eq!(volumetric_weight, 2_000);
    }

    #[test]
    fn test_quote_parcel_shipping_uses_higher_chargeable_weight() {
        let light_but_bulky_parcel = ShippingQuoteInput {
            actual_weight_grams: 500,
            length_cm: 30,
            width_cm: 20,
            height_cm: 20,
            distance_km: 100,
            is_express_service: false,
        };

        let quoted_fee = quote_parcel_shipping_rupiah(light_but_bulky_parcel);

        assert_eq!(quoted_fee, 21_500);
    }

    #[test]
    fn test_recommend_implementation_language_paths() {
        let low_latency_choice = recommend_implementation_language(WorkloadProfile {
            requires_predictable_low_latency: true,
            memory_constrained_environment: false,
            needs_wasm_or_native_extension: false,
            rapid_crud_prototype_priority: false,
        });
        let crud_choice = recommend_implementation_language(WorkloadProfile {
            requires_predictable_low_latency: false,
            memory_constrained_environment: false,
            needs_wasm_or_native_extension: false,
            rapid_crud_prototype_priority: true,
        });

        assert_eq!(low_latency_choice.recommended_language, "Rust");
        assert_eq!(crud_choice.recommended_language, "Go atau TypeScript");
    }
}
