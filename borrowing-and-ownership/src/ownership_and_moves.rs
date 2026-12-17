/**
 * Menyimpan dimensi fisik paket CXB Parcels dalam sentimeter.
 * Karena seluruh field berupa integer primitif di *stack*, tipe ini aman
 * mengimplementasikan `Copy` sehingga penugasan menyalin nilai secara implisit.
 */
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct ParcelDimensions {
    pub length_centimeters: u32,
    pub width_centimeters: u32,
    pub height_centimeters: u32,
}

impl ParcelDimensions {
    /**
     * Menghitung volume paket dalam sentimeter kubik untuk penentuan kapasitas rak armada.
     */
    pub fn volume_cubic_centimeters(self) -> u32 {
        self.length_centimeters * self.width_centimeters * self.height_centimeters
    }
}

/**
 * Menyimpan manifest pengiriman yang dialokasikan di *heap* (`String` dan `Vec<String>`).
 * Tipe ini tidak mengimplementasikan `Copy` agar perpindahan kepemilikan (*move*)
 * menjadi bawaan dan duplikasi memori hanya terjadi secara eksplisit melalui `Clone`.
 */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParcelManifest {
    pub batch_code: String,
    pub tracking_numbers: Vec<String>,
}

/**
 * Mengambil alih kepemilikan (*move*) sebuah `ParcelManifest`, menambahkan stempel
 * keberangkatan, lalu mengembalikan kepemilikannya kepada pemanggil.
 */
pub fn seal_and_transfer_manifest(mut manifest: ParcelManifest, hub_code: &str) -> ParcelManifest {
    manifest.batch_code = format!("{}-SEALED-{}", manifest.batch_code, hub_code);

    manifest
}

/**
 * Mengonsumsi `ParcelManifest` secara penuh untuk menghasilkan ringkasan arsip
 * sehingga manifest asli tidak lagi dapat dimodifikasi setelah dikirim.
 */
pub fn finalize_manifest_summary(manifest: ParcelManifest) -> String {
    format!(
        "Batch {} berisi {} paket selesai dikirim",
        manifest.batch_code,
        manifest.tracking_numbers.len()
    )
}

/**
 * Menjalankan demonstrasi Kuliah 13–15 mengenai perbedaan perilaku *stack* (`Copy`)
 * dan *heap* (*move* serta `Clone`) dalam pemrosesan manifest CXB Parcels.
 */
pub fn run_demo() {
    let original_dimensions = ParcelDimensions {
        length_centimeters: 30,
        width_centimeters: 20,
        height_centimeters: 15,
    };
    let copied_dimensions = original_dimensions;
    println!(
        "Copy (stack) -> asli: {} cm3, salinan: {} cm3",
        original_dimensions.volume_cubic_centimeters(),
        copied_dimensions.volume_cubic_centimeters()
    );

    let initial_manifest = ParcelManifest {
        batch_code: String::from("BATCH-JKT-01"),
        tracking_numbers: vec![String::from("CXB-1001"), String::from("CXB-1002")],
    };

    let audit_backup_manifest = initial_manifest.clone();
    let sealed_manifest = seal_and_transfer_manifest(initial_manifest, "CGK");
    let final_report = finalize_manifest_summary(sealed_manifest);

    println!(
        "Clone arsip audit masih tersedia: {}",
        audit_backup_manifest.batch_code
    );
    println!("Hasil setelah move kepemilikan: {final_report}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan tipe `Copy` tetap valid dipakai setelah disalin ke variabel baru.
     */
    #[test]
    fn copy_type_remains_usable_after_assignment() {
        let primary_box = ParcelDimensions {
            length_centimeters: 10,
            width_centimeters: 10,
            height_centimeters: 5,
        };
        let duplicate_box = primary_box;

        assert_eq!(primary_box.volume_cubic_centimeters(), 500);
        assert_eq!(duplicate_box, primary_box);
    }

    /**
     * Memastikan `Clone` menghasilkan salinan *heap* independen yang tidak terpengaruh
     * oleh mutasi pada manifest yang dipindahkan kepemilikannya.
     */
    #[test]
    fn clone_creates_independent_heap_copy() {
        let original_manifest = ParcelManifest {
            batch_code: String::from("BATCH-BDG-02"),
            tracking_numbers: vec![String::from("CXB-2001")],
        };
        let backup_manifest = original_manifest.clone();
        let sealed_manifest = seal_and_transfer_manifest(original_manifest, "BDO");

        assert_eq!(backup_manifest.batch_code, "BATCH-BDG-02");
        assert_eq!(sealed_manifest.batch_code, "BATCH-BDG-02-SEALED-BDO");

        let summary = finalize_manifest_summary(sealed_manifest);
        assert!(summary.contains("BATCH-BDG-02-SEALED-BDO"));
        assert!(summary.contains("1 paket"));
    }
}
