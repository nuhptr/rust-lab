use std::cell::RefCell;
use std::rc::Rc;

/**
 * Penjaga kunci gerbang depot CXB Parcels yang menerapkan pola RAII melalui trait `Drop`.
 * Saat nilai ini keluar dari *scope*, gerbang otomatis ditutup dan dicatat ke log audit.
 */
pub struct DepotGateLock {
    gate_name: String,
    audit_log: Rc<RefCell<Vec<String>>>,
}

impl DepotGateLock {
    /**
     * Membuka kunci gerbang depot dan mencatat peristiwa pembukaan ke dalam log audit.
     */
    pub fn acquire(gate_name: &str, audit_log: Rc<RefCell<Vec<String>>>) -> Self {
        audit_log
            .borrow_mut()
            .push(format!("LOCK_ACQUIRED:{gate_name}"));

        Self {
            gate_name: gate_name.to_string(),
            audit_log,
        }
    }

    /**
     * Mengembalikan nama gerbang yang sedang dikunci melalui referensi *immutable*.
     */
    pub fn gate_name(&self) -> &str {
        &self.gate_name
    }
}

impl Drop for DepotGateLock {
    /**
     * Secara otomatis melepas kunci gerbang depot ketika penjaga keluar dari *scope*
     * atau dibebaskan lebih awal melalui `std::mem::drop`.
     */
    fn drop(&mut self) {
        self.audit_log
            .borrow_mut()
            .push(format!("LOCK_RELEASED:{}", self.gate_name));
    }
}

/**
 * Menghitung total berat seluruh paket melalui referensi *immutable* (`&[u32]`)
 * sehingga banyak fungsi pembaca dapat memeriksa daftar berat secara bersamaan.
 */
pub fn sum_parcel_weights(parcel_weights_grams: &[u32]) -> u32 {
    parcel_weights_grams.iter().sum()
}

/**
 * Menambahkan berat kemasan pelindung ke setiap paket secara langsung (*in-place*)
 * menggunakan referensi *mutable* eksklusif (`&mut [u32]`).
 */
pub fn add_packaging_tare_weight(parcel_weights_grams: &mut [u32], tare_grams: u32) {
    for parcel_weight in parcel_weights_grams.iter_mut() {
        *parcel_weight += tare_grams;
    }
}

/**
 * Menjalankan skenario pembukaan dan penutupan dua gerbang depot untuk membuktikan
 * urutan pemanggilan `Drop` secara LIFO (*Last-In, First-Out*) serta pelepasan dini.
 */
pub fn simulate_depot_gate_lifecycle() -> Vec<String> {
    let audit_log = Rc::new(RefCell::new(Vec::new()));

    {
        let north_gate = DepotGateLock::acquire("GERBANG-UTARA", Rc::clone(&audit_log));
        let south_gate = DepotGateLock::acquire("GERBANG-SELATAN", Rc::clone(&audit_log));

        audit_log.borrow_mut().push(format!(
            "DISPATCH_ACTIVE:{}+{}",
            north_gate.gate_name(),
            south_gate.gate_name()
        ));

        std::mem::drop(south_gate);
        audit_log
            .borrow_mut()
            .push(String::from("SOUTH_CLOSED_EARLY"));
    }

    Rc::try_unwrap(audit_log)
        .map(RefCell::into_inner)
        .unwrap_or_default()
}

/**
 * Menjalankan demonstrasi Kuliah 16–18 mengenai referensi *immutable*, referensi
 * *mutable* (termasuk *Non-Lexical Lifetimes*), dan pelepasan sumber daya `Drop`.
 */
pub fn run_demo() {
    let mut parcel_weights = vec![1_200, 2_500, 800];

    let first_reader = &parcel_weights;
    let second_reader = &parcel_weights;
    println!(
        "Dua referensi immutable bersamaan -> total: {}g, jumlah paket: {}",
        sum_parcel_weights(first_reader),
        second_reader.len()
    );

    add_packaging_tare_weight(&mut parcel_weights, 150);
    println!("Setelah referensi mutable tambah kemasan 150g: {parcel_weights:?}");

    println!("Urutan event RAII DepotGateLock:");

    for event_entry in simulate_depot_gate_lifecycle() {
        println!("  - {event_entry}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan peminjaman *immutable* dan *mutable* mematuhi aturan *borrow checker*
     * serta memperbarui elemen *slice* secara akurat.
     */
    #[test]
    fn shared_and_mutable_borrows_update_weights() {
        let mut weights = vec![1_000, 2_000];
        let initial_total = sum_parcel_weights(&weights);
        assert_eq!(initial_total, 3_000);

        add_packaging_tare_weight(&mut weights, 250);
        assert_eq!(weights, vec![1_250, 2_250]);
        assert_eq!(sum_parcel_weights(&weights), 3_500);
    }

    /**
     * Memastikan `DepotGateLock` melepas sumber daya tepat saat `std::mem::drop`
     * dipanggil dan saat *scope* berakhir.
     */
    #[test]
    fn depot_gate_lock_drops_in_deterministic_order() {
        let recorded_events = simulate_depot_gate_lifecycle();

        assert_eq!(
            recorded_events,
            vec![
                "LOCK_ACQUIRED:GERBANG-UTARA",
                "LOCK_ACQUIRED:GERBANG-SELATAN",
                "DISPATCH_ACTIVE:GERBANG-UTARA+GERBANG-SELATAN",
                "LOCK_RELEASED:GERBANG-SELATAN",
                "SOUTH_CLOSED_EARLY",
                "LOCK_RELEASED:GERBANG-UTARA",
            ]
        );
    }
}
