/**
 * Generator kode resi berurutan milik CXB Parcels yang mengimplementasikan trait `Iterator`
 * secara kustom untuk menghasilkan batch nomor resi secara lazy.
 */
#[derive(Debug, Clone)]
pub struct TrackingBatchGenerator {
    prefix: String,
    next_sequence: u32,
    max_sequence: u32,
}

impl TrackingBatchGenerator {
    /**
     * Membuat generator batch nomor resi dari urutan `start_sequence` hingga `max_sequence` (inklusif).
     */
    pub fn new(prefix: &str, start_sequence: u32, max_sequence: u32) -> Self {
        Self {
            prefix: prefix.to_string(),
            next_sequence: start_sequence,
            max_sequence,
        }
    }
}

impl Iterator for TrackingBatchGenerator {
    type Item = String;

    /**
     * Menghasilkan nomor resi berikutnya sampai batas `max_sequence` tercapai.
     */
    fn next(&mut self) -> Option<Self::Item> {
        if self.next_sequence > self.max_sequence {
            return None;
        }

        let current_number = self.next_sequence;
        self.next_sequence += 1;

        Some(format!("{}-{:04}", self.prefix, current_number))
    }
}

/**
 * Representasi pengiriman siap berangkat yang digunakan dalam pipeline iterator.
 */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShipmentItem {
    pub tracking_code: String,
    pub weight_grams: u32,
    pub is_express: bool,
    pub shipping_fee_rupiah: u32,
}

/**
 * Merangkum jumlah dan total pendapatan dari paket layanan kilat (*express*)
 * dalam satu lintasan menggunakan rantai `filter`, `map`, dan `fold`.
 */
pub fn summarize_express_shipments(shipments: &[ShipmentItem]) -> (usize, u32) {
    shipments
        .iter()
        .filter(|shipment| shipment.is_express)
        .map(|shipment| shipment.shipping_fee_rupiah)
        .fold((0, 0), |(express_count, total_revenue), fee_rupiah| {
            (express_count + 1, total_revenue + fee_rupiah)
        })
}

/**
 * Memisahkan daftar pengiriman menjadi dua kelompok (paket berat dan paket ringan)
 * dalam satu lintasan menggunakan konsumen `partition`.
 */
pub fn partition_by_weight(
    shipments: &[ShipmentItem],
    heavy_threshold_grams: u32,
) -> (Vec<&ShipmentItem>, Vec<&ShipmentItem>) {
    shipments
        .iter()
        .partition(|shipment| shipment.weight_grams >= heavy_threshold_grams)
}

/**
 * Menyusun daftar cetak pengiriman bernomor urut menggunakan adaptor `enumerate` dan `map`.
 */
pub fn format_numbered_dispatch_list(shipments: &[ShipmentItem]) -> Vec<String> {
    shipments
        .iter()
        .enumerate()
        .map(|(index, shipment)| {
            let service_label = if shipment.is_express {
                "EXPRESS"
            } else {
                "REGULER"
            };

            format!(
                "{}. {} [{}] - {}g (Rp{})",
                index + 1,
                shipment.tracking_code,
                service_label,
                shipment.weight_grams,
                shipment.shipping_fee_rupiah
            )
        })
        .collect()
}

/**
 * Menjalankan demonstrasi Kuliah 32–33 tentang custom `Iterator` dan pipeline iterator
 * (`filter`, `map`, `fold`, `partition`, `enumerate`) pada pengiriman CXB Parcels.
 */
pub fn run() {
    let generated_codes: Vec<String> = TrackingBatchGenerator::new("CXB", 1, 4).collect();
    println!("  Batch resi kustom: {:?}", generated_codes);

    let shipments = vec![
        ShipmentItem {
            tracking_code: generated_codes[0].clone(),
            weight_grams: 1_200,
            is_express: true,
            shipping_fee_rupiah: 28_000,
        },
        ShipmentItem {
            tracking_code: generated_codes[1].clone(),
            weight_grams: 6_500,
            is_express: false,
            shipping_fee_rupiah: 45_000,
        },
        ShipmentItem {
            tracking_code: generated_codes[2].clone(),
            weight_grams: 5_200,
            is_express: true,
            shipping_fee_rupiah: 55_000,
        },
        ShipmentItem {
            tracking_code: generated_codes[3].clone(),
            weight_grams: 900,
            is_express: false,
            shipping_fee_rupiah: 15_000,
        },
    ];

    let (express_count, express_revenue) = summarize_express_shipments(&shipments);
    let (heavy_parcels, light_parcels) = partition_by_weight(&shipments, 5_000);
    let dispatch_lines = format_numbered_dispatch_list(&shipments);

    println!("  Ringkasan EXPRESS: {express_count} paket, total Rp{express_revenue}");
    println!(
        "  Partisi berat (>=5kg): {} berat, {} ringan",
        heavy_parcels.len(),
        light_parcels.len()
    );

    for dispatch_line in dispatch_lines {
        println!("    {dispatch_line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan `TrackingBatchGenerator` menghasilkan urutan resi yang tepat lalu berhenti.
     */
    #[test]
    fn generates_bounded_tracking_sequence() {
        let codes: Vec<String> = TrackingBatchGenerator::new("CXB", 10, 12).collect();

        assert_eq!(codes, vec!["CXB-0010", "CXB-0011", "CXB-0012"]);
    }

    /**
     * Memastikan pipeline `filter` + `map` + `fold`, `partition`, dan `enumerate` bekerja akurat.
     */
    #[test]
    fn processes_shipment_pipelines_accurately() {
        let shipments = vec![
            ShipmentItem {
                tracking_code: String::from("CXB-0001"),
                weight_grams: 2_000,
                is_express: true,
                shipping_fee_rupiah: 30_000,
            },
            ShipmentItem {
                tracking_code: String::from("CXB-0002"),
                weight_grams: 7_000,
                is_express: false,
                shipping_fee_rupiah: 50_000,
            },
            ShipmentItem {
                tracking_code: String::from("CXB-0003"),
                weight_grams: 5_500,
                is_express: true,
                shipping_fee_rupiah: 60_000,
            },
        ];

        assert_eq!(summarize_express_shipments(&shipments), (2, 90_000));

        let (heavy_parcels, light_parcels) = partition_by_weight(&shipments, 5_000);
        assert_eq!(heavy_parcels.len(), 2);
        assert_eq!(light_parcels.len(), 1);

        let lines = format_numbered_dispatch_list(&shipments);
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("1. CXB-0001 [EXPRESS]"));
        assert!(lines[1].starts_with("2. CXB-0002 [REGULER]"));
    }
}
