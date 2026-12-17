use std::cmp::Ordering;
use std::fmt;

/**
Kontrak perilaku bagi entitas pengiriman CXB Parcels yang memiliki kode resi,
berat gram, dan kalkulasi ongkos kirim standar.
*/
pub trait Shippable {
    /**
    Mengembalikan kode resi unik paket untuk pelacakan operasional.
    */
    fn tracking_code(&self) -> &str;

    /**
    Mengembalikan berat paket dalam satuan gram.
    */
    fn weight_grams(&self) -> u32;

    /**
    Menghitung biaya pengiriman paket dalam satuan Rupiah.
    */
    fn shipping_cost_rupiah(&self) -> u64;

    /**
    Menyusun ringkasan label pengiriman standar menggunakan implementasi default trait.
    */
    fn shipping_summary(&self) -> String {
        format!(
            "[{}] {}g -> Rp{}",
            self.tracking_code(),
            self.weight_grams(),
            self.shipping_cost_rupiah()
        )
    }
}

/**
Wadah generik untuk mengelompokkan sekumpulan item dalam satu batch pengiriman
CXB Parcels tanpa bergantung pada satu tipe paket tertentu.
*/
#[derive(Debug, Clone)]
pub struct BatchContainer<Item> {
    batch_code: String,
    items: Vec<Item>,
}

impl<Item> BatchContainer<Item> {
    /**
    Membuat wadah batch kosong baru dengan kode batch pengiriman tertentu.
    */
    pub fn new(batch_code: impl Into<String>) -> Self {
        Self {
            batch_code: batch_code.into(),
            items: Vec::new(),
        }
    }

    /**
    Menambahkan satu item baru ke dalam daftar muatan batch.
    */
    pub fn add_item(&mut self, item: Item) {
        self.items.push(item);
    }

    /**
    Mengembalikan kode identitas batch pengiriman.
    */
    pub fn batch_code(&self) -> &str {
        &self.batch_code
    }

    /**
    Mengembalikan irisan baca-saja dari seluruh item yang tersimpan dalam batch.
    */
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /**
    Mengembalikan jumlah item yang saat ini berada di dalam batch.
    */
    pub fn item_count(&self) -> usize {
        self.items.len()
    }

    /**
    Memeriksa apakah wadah batch belum memiliki muatan sama sekali.
    */
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<Item> BatchContainer<Item>
where
    Item: Shippable,
{
    /**
    Menjumlahkan total biaya pengiriman seluruh item `Shippable` di dalam batch.
    */
    pub fn total_shipping_cost_rupiah(&self) -> u64 {
        self.items.iter().map(Shippable::shipping_cost_rupiah).sum()
    }

    /**
    Mencari item terberat dalam batch untuk keperluan penyeimbangan muatan armada.
    */
    pub fn heaviest_item(&self) -> Option<&Item> {
        self.items.iter().max_by_key(|item| item.weight_grams())
    }
}

/**
Representasi data mentah paket dari formulir intake sebelum dikonversi menjadi
entitas `StandardParcel` yang siap diproses.
*/
#[derive(Debug, Clone)]
pub struct RawParcelRecord {
    pub tracking_code: String,
    pub destination_city: String,
    pub weight_grams: u32,
}

/**
Entitas paket standar CXB Parcels yang mengimplementasikan trait bisnis `Shippable`
serta standard traits (`Display`, `Default`, `From`, dan `Ord`).
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandardParcel {
    pub tracking_code: String,
    pub destination_city: String,
    pub weight_grams: u32,
}

impl StandardParcel {
    /**
    Membuat entitas `StandardParcel` baru dari parameter lengkap pengiriman.
    */
    pub fn new(
        tracking_code: impl Into<String>,
        destination_city: impl Into<String>,
        weight_grams: u32,
    ) -> Self {
        Self {
            tracking_code: tracking_code.into(),
            destination_city: destination_city.into(),
            weight_grams,
        }
    }
}

impl Shippable for StandardParcel {
    /**
    Mengembalikan kode resi paket standar.
    */
    fn tracking_code(&self) -> &str {
        &self.tracking_code
    }

    /**
    Mengembalikan berat paket standar dalam gram.
    */
    fn weight_grams(&self) -> u32 {
        self.weight_grams
    }

    /**
    Menghitung biaya kirim paket standar berdasarkan tarif dasar Rp12.000
    ditambah Rp5 per gram.
    */
    fn shipping_cost_rupiah(&self) -> u64 {
        let base_tariff_rupiah: u64 = 12_000;
        let weight_tariff_rupiah = u64::from(self.weight_grams) * 5;

        base_tariff_rupiah + weight_tariff_rupiah
    }
}

impl Default for StandardParcel {
    /**
    Menyediakan paket bawaan untuk kebutuhan template pengujian atau fallback intake
    dengan tujuan default Jakarta dan berat 1.000 gram.
    */
    fn default() -> Self {
        Self {
            tracking_code: String::from("CXB-DEFAULT-000"),
            destination_city: String::from("Jakarta"),
            weight_grams: 1_000,
        }
    }
}

impl From<RawParcelRecord> for StandardParcel {
    /**
    Mengonversi catatan mentah intake menjadi `StandardParcel` dengan normalisasi
    kode resi menjadi huruf kapital dan membersihkan spasi tepi.
    */
    fn from(raw_record: RawParcelRecord) -> Self {
        Self {
            tracking_code: raw_record.tracking_code.trim().to_uppercase(),
            destination_city: raw_record.destination_city.trim().to_string(),
            weight_grams: raw_record.weight_grams,
        }
    }
}

impl fmt::Display for StandardParcel {
    /**
    Memformat detail paket standar dalam format ramah baca untuk log operasional
    dan cetakan resi terminal.
    */
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Parcel {} -> {} ({}g, Rp{})",
            self.tracking_code,
            self.destination_city,
            self.weight_grams,
            self.shipping_cost_rupiah()
        )
    }
}

impl Ord for StandardParcel {
    /**
    Mengurutkan paket berdasarkan berat dari paling ringan ke paling berat,
    lalu menggunakan kode resi dan kota tujuan sebagai pemecah seri.
    */
    fn cmp(&self, other: &Self) -> Ordering {
        self.weight_grams
            .cmp(&other.weight_grams)
            .then_with(|| self.tracking_code.cmp(&other.tracking_code))
            .then_with(|| self.destination_city.cmp(&other.destination_city))
    }
}

impl PartialOrd for StandardParcel {
    /**
    Mendelegasikan perbandingan parsial langsung ke implementasi total `Ord`.
    */
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/**
Mendemonstrasikan penggunaan `BatchContainer<Item>`, trait `Shippable`,
serta standard traits (`Display`, `From`, `Default`, `Ord`) pada skenario CXB Parcels.
*/
pub fn run_demo() {
    let raw_intake = RawParcelRecord {
        tracking_code: String::from("  cxb-2026-101  "),
        destination_city: String::from(" Bandung "),
        weight_grams: 1_400,
    };

    let converted_parcel = StandardParcel::from(raw_intake);
    let express_parcel = StandardParcel::new("CXB-2026-102", "Surabaya", 2_600);
    let fallback_parcel = StandardParcel::default();

    let mut parcel_batch = BatchContainer::new("BATCH-JKT-01");
    let was_initially_empty = parcel_batch.is_empty();
    parcel_batch.add_item(converted_parcel);
    parcel_batch.add_item(express_parcel);
    parcel_batch.add_item(fallback_parcel);

    println!(
        "Batch {} (kosong awal: {was_initially_empty}) berisi {} paket (total ongkir: Rp{})",
        parcel_batch.batch_code(),
        parcel_batch.item_count(),
        parcel_batch.total_shipping_cost_rupiah()
    );

    let mut sorted_parcels = parcel_batch.items().to_vec();
    sorted_parcels.sort();

    for parcel in &sorted_parcels {
        println!("  - {parcel} | ringkasan: {}", parcel.shipping_summary());
    }

    if let Some(heaviest_parcel) = parcel_batch.heaviest_item() {
        println!("Paket terberat di batch: {heaviest_parcel}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_raw_record_using_from_trait() {
        let raw_record = RawParcelRecord {
            tracking_code: String::from(" cxb-889 "),
            destination_city: String::from(" Semarang "),
            weight_grams: 800,
        };

        let parcel = StandardParcel::from(raw_record);

        assert_eq!(parcel.tracking_code, "CXB-889");
        assert_eq!(parcel.destination_city, "Semarang");
        assert_eq!(parcel.weight_grams, 800);
        assert_eq!(parcel.shipping_cost_rupiah(), 16_000);
    }

    #[test]
    fn computes_batch_totals_and_heaviest_item() {
        let mut parcel_batch = BatchContainer::new("BATCH-TEST");
        assert!(parcel_batch.is_empty());

        parcel_batch.add_item(StandardParcel::default());
        parcel_batch.add_item(StandardParcel::new("CXB-200", "Medan", 3_000));

        assert_eq!(parcel_batch.item_count(), 2);
        assert_eq!(parcel_batch.total_shipping_cost_rupiah(), 17_000 + 27_000);
        assert_eq!(
            parcel_batch.heaviest_item().map(Shippable::tracking_code),
            Some("CXB-200")
        );
    }

    #[test]
    fn orders_parcels_by_weight_and_formats_display() {
        let heavy_parcel = StandardParcel::new("CXB-002", "Bali", 2_000);
        let light_parcel = StandardParcel::new("CXB-001", "Solo", 500);

        assert!(light_parcel < heavy_parcel);
        assert_eq!(
            light_parcel.to_string(),
            "Parcel CXB-001 -> Solo (500g, Rp14500)"
        );
    }
}
