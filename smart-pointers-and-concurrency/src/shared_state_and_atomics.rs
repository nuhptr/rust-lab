use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

/**
Buku besar pengiriman bersama yang dilindungi `Mutex` untuk mencatat daftar
kode resi yang telah diberangkatkan dari berbagai thread pekerja.
*/
#[derive(Debug, Default)]
pub struct DispatchLedger {
    dispatched_codes: Vec<String>,
}

impl DispatchLedger {
    /**
    Mencatat satu kode resi baru ke dalam daftar pengiriman yang sudah berangkat.
    */
    pub fn record_dispatch(&mut self, tracking_code: String) {
        self.dispatched_codes.push(tracking_code);
    }

    /**
    Mengembalikan jumlah total resi yang sudah tercatat di buku besar.
    */
    pub fn total_dispatched(&self) -> usize {
        self.dispatched_codes.len()
    }
}

/**
Gudang sementara berkapasitas paket yang dipakai untuk mendemonstrasikan
transfer stok aman tanpa deadlock melalui pengurutan lock deterministik.
*/
#[derive(Debug)]
pub struct WarehouseVault {
    pub vault_name: String,
    pub parcel_count: u32,
}

impl WarehouseVault {
    /**
    Membuat gudang penyimpanan paket baru dengan nama dan stok awal tertentu.
    */
    pub fn new(vault_name: impl Into<String>, parcel_count: u32) -> Self {
        Self {
            vault_name: vault_name.into(),
            parcel_count,
        }
    }
}

/**
Memindahkan sejumlah paket dari `source_vault` ke `target_vault` tanpa risiko
deadlock dengan selalu mengunci kedua `Mutex` mengikuti urutan alamat memori
pointer `Arc::as_ptr` secara konsisten.
*/
pub fn transfer_parcels_safely(
    source_vault: &Arc<Mutex<WarehouseVault>>,
    target_vault: &Arc<Mutex<WarehouseVault>>,
    transfer_amount: u32,
) -> bool {
    let source_address = Arc::as_ptr(source_vault) as usize;
    let target_address = Arc::as_ptr(target_vault) as usize;

    if source_address == target_address {
        return true;
    }

    if source_address < target_address {
        let mut source_guard = source_vault
            .lock()
            .expect("mutex gudang sumber tidak boleh poisoned");
        let mut target_guard = target_vault
            .lock()
            .expect("mutex gudang tujuan tidak boleh poisoned");

        if source_guard.parcel_count < transfer_amount {
            return false;
        }

        source_guard.parcel_count -= transfer_amount;
        target_guard.parcel_count += transfer_amount;

        true
    } else {
        let mut target_guard = target_vault
            .lock()
            .expect("mutex gudang tujuan tidak boleh poisoned");
        let mut source_guard = source_vault
            .lock()
            .expect("mutex gudang sumber tidak boleh poisoned");

        if source_guard.parcel_count < transfer_amount {
            return false;
        }

        source_guard.parcel_count -= transfer_amount;
        target_guard.parcel_count += transfer_amount;

        true
    }
}

/**
Menjalankan simulasi pencatatan resi paralel menggunakan `Arc<Mutex<DispatchLedger>>`
serta penghitung bebas lock `Arc<AtomicUsize>` secara bersamaan.
*/
pub fn simulate_concurrent_dispatch(
    worker_count: usize,
    parcels_per_worker: usize,
) -> (usize, usize) {
    let shared_ledger = Arc::new(Mutex::new(DispatchLedger::default()));
    let atomic_counter = Arc::new(AtomicUsize::new(0));
    let mut worker_handles = Vec::with_capacity(worker_count);

    for worker_index in 0..worker_count {
        let ledger_clone = Arc::clone(&shared_ledger);
        let counter_clone = Arc::clone(&atomic_counter);

        let worker_handle = thread::spawn(move || {
            for parcel_index in 0..parcels_per_worker {
                let tracking_code = format!("CXB-W{worker_index}-P{parcel_index}");

                {
                    let mut ledger_guard = ledger_clone
                        .lock()
                        .expect("mutex ledger tidak boleh poisoned");
                    ledger_guard.record_dispatch(tracking_code);
                }

                counter_clone.fetch_add(1, Ordering::SeqCst);
            }
        });

        worker_handles.push(worker_handle);
    }

    for worker_handle in worker_handles {
        worker_handle
            .join()
            .expect("thread pengiriman tidak boleh panic");
    }

    let ledger_total = shared_ledger
        .lock()
        .expect("mutex ledger tidak boleh poisoned")
        .total_dispatched();
    let atomic_total = atomic_counter.load(Ordering::SeqCst);

    (ledger_total, atomic_total)
}

/**
Mendemonstrasikan pembacaan tabel rute secara paralel menggunakan `Arc<RwLock<HashMap>>`
yang mengizinkan banyak thread pembaca berjalan bersamaan.
*/
pub fn lookup_routes_concurrently(city_queries: &[&str]) -> Vec<Option<String>> {
    let mut initial_routes = HashMap::new();
    initial_routes.insert(String::from("Bandung"), String::from("Hub-Jabar-01"));
    initial_routes.insert(String::from("Surabaya"), String::from("Hub-Jatim-01"));
    initial_routes.insert(String::from("Medan"), String::from("Hub-Sumut-01"));

    let route_table = Arc::new(RwLock::new(initial_routes));

    {
        let mut writer_guard = route_table
            .write()
            .expect("rwlock tabel rute tidak boleh poisoned");
        writer_guard.insert(String::from("Makassar"), String::from("Hub-Sulsel-01"));
    }

    let mut reader_handles = Vec::with_capacity(city_queries.len());

    for &city_name in city_queries {
        let table_clone = Arc::clone(&route_table);
        let owned_city = city_name.to_string();

        let reader_handle = thread::spawn(move || {
            let reader_guard = table_clone
                .read()
                .expect("rwlock tabel rute tidak boleh poisoned");

            reader_guard.get(&owned_city).cloned()
        });

        reader_handles.push(reader_handle);
    }

    reader_handles
        .into_iter()
        .map(|handle| {
            handle
                .join()
                .expect("thread pembaca rute tidak boleh panic")
        })
        .collect()
}

/**
Mendemonstrasikan `Arc<Mutex<_>>`, `Arc<RwLock<_>>`, `AtomicUsize`, dan
penghindaran deadlock pada transfer paket dua arah antar gudang.
*/
pub fn run_demo() {
    let (ledger_total, atomic_total) = simulate_concurrent_dispatch(4, 25);
    println!("Dispatch paralel -> ledger Mutex: {ledger_total}, AtomicUsize: {atomic_total}");

    let route_results = lookup_routes_concurrently(&["Bandung", "Makassar", "Jayapura"]);
    println!("Hasil lookup paralel RwLock: {route_results:?}");

    let vault_alpha = Arc::new(Mutex::new(WarehouseVault::new("Gudang-Alpha", 100)));
    let vault_beta = Arc::new(Mutex::new(WarehouseVault::new("Gudang-Beta", 100)));

    let alpha_for_first = Arc::clone(&vault_alpha);
    let beta_for_first = Arc::clone(&vault_beta);
    let first_transfer = thread::spawn(move || {
        for _ in 0..20 {
            transfer_parcels_safely(&alpha_for_first, &beta_for_first, 1);
        }
    });

    let alpha_for_second = Arc::clone(&vault_alpha);
    let beta_for_second = Arc::clone(&vault_beta);
    let second_transfer = thread::spawn(move || {
        for _ in 0..20 {
            transfer_parcels_safely(&beta_for_second, &alpha_for_second, 1);
        }
    });

    first_transfer.join().expect("transfer pertama selesai");
    second_transfer.join().expect("transfer kedua selesai");

    let alpha_guard = vault_alpha.lock().expect("lock alpha");
    let beta_guard = vault_beta.lock().expect("lock beta");
    println!(
        "Transfer dua arah bebas deadlock -> {}: {}, {}: {} (total: {})",
        alpha_guard.vault_name,
        alpha_guard.parcel_count,
        beta_guard.vault_name,
        beta_guard.parcel_count,
        alpha_guard.parcel_count + beta_guard.parcel_count
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_mutex_ledger_and_atomic_counter_in_sync() {
        let (ledger_total, atomic_total) = simulate_concurrent_dispatch(4, 30);

        assert_eq!(ledger_total, 120);
        assert_eq!(atomic_total, 120);
    }

    #[test]
    fn reads_updated_routes_concurrently_with_rwlock() {
        let results = lookup_routes_concurrently(&["Bandung", "Makassar", "Unknown"]);

        assert_eq!(
            results,
            vec![
                Some(String::from("Hub-Jabar-01")),
                Some(String::from("Hub-Sulsel-01")),
                None,
            ]
        );
    }

    #[test]
    fn preserves_total_inventory_during_bidirectional_transfers_without_deadlock() {
        let vault_west = Arc::new(Mutex::new(WarehouseVault::new("Barat", 50)));
        let vault_east = Arc::new(Mutex::new(WarehouseVault::new("Timur", 50)));

        let west_clone_one = Arc::clone(&vault_west);
        let east_clone_one = Arc::clone(&vault_east);
        let thread_one = thread::spawn(move || {
            for _ in 0..30 {
                assert!(transfer_parcels_safely(&west_clone_one, &east_clone_one, 1));
            }
        });

        let west_clone_two = Arc::clone(&vault_west);
        let east_clone_two = Arc::clone(&vault_east);
        let thread_two = thread::spawn(move || {
            for _ in 0..30 {
                assert!(transfer_parcels_safely(&east_clone_two, &west_clone_two, 1));
            }
        });

        thread_one.join().expect("thread satu tidak boleh panic");
        thread_two.join().expect("thread dua tidak boleh panic");

        let final_west = vault_west.lock().expect("lock barat").parcel_count;
        let final_east = vault_east.lock().expect("lock timur").parcel_count;

        assert_eq!(final_west + final_east, 100);
    }
}
