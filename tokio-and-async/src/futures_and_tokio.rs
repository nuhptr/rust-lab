use std::sync::{Arc, Mutex};
use std::time::Duration;

/**
Merepresentasikan hasil pemeriksaan status paket dari satu pos sortir CXB Parcels.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointReport {
    pub tracking_code: String,
    pub hub_name: String,
    pub status_message: String,
}

/**
Menyimulasikan pengambilan status paket secara asinkron dari pos sortir tertentu
tanpa memblokir thread worker Tokio.
*/
pub async fn fetch_checkpoint_report(
    tracking_code: &str,
    hub_name: &str,
    simulated_delay_millis: u64,
) -> CheckpointReport {
    tokio::time::sleep(Duration::from_millis(simulated_delay_millis)).await;

    CheckpointReport {
        tracking_code: tracking_code.to_string(),
        hub_name: hub_name.to_string(),
        status_message: format!("Paket {tracking_code} terverifikasi di {hub_name}"),
    }
}

/**
Menghitung hash integritas manifes secara CPU-bound melalui `spawn_blocking`
agar thread executor async Tokio tidak terblokir oleh komputasi berat.
*/
pub async fn compute_manifest_digest_offloaded(manifest_payload: String) -> u64 {
    let join_handle = tokio::task::spawn_blocking(move || {
        let mut rolling_digest: u64 = 14_695_981_039_346_656_037;

        for byte_value in manifest_payload.as_bytes() {
            rolling_digest ^= u64::from(*byte_value);
            rolling_digest = rolling_digest.wrapping_mul(1_099_511_628_211);
        }

        rolling_digest
    });

    join_handle
        .await
        .expect("task komputasi manifes tidak boleh panic")
}

/**
Mencatat paket yang diproses ke counter bersama dengan melepaskan `MutexGuard`
sebelum titik `.await` guna menghindari jebakan holding lock across await.
*/
pub async fn record_processed_parcel(
    shared_processed_counter: Arc<Mutex<usize>>,
    tracking_code: String,
) -> usize {
    let updated_total = {
        let mut counter_guard = shared_processed_counter
            .lock()
            .expect("mutex counter harus valid");
        *counter_guard += 1;

        *counter_guard
    };

    tokio::time::sleep(Duration::from_millis(5)).await;
    println!("  [counter] Paket {tracking_code} tercatat (total: {updated_total})");

    updated_total
}

/**
Menjalankan beberapa pemeriksaan hub secara paralel menggunakan `tokio::join!`
dan mengembalikan daftar laporan dari seluruh hub.
*/
pub async fn collect_parallel_checkpoints(tracking_code: &str) -> Vec<CheckpointReport> {
    let (origin_report, transit_report, destination_report) = tokio::join!(
        fetch_checkpoint_report(tracking_code, "Hub Jakarta Barat", 10),
        fetch_checkpoint_report(tracking_code, "Hub Semarang Transit", 15),
        fetch_checkpoint_report(tracking_code, "Hub Surabaya Timur", 8),
    );

    vec![origin_report, transit_report, destination_report]
}

/**
Menjalankan demo lengkap Lectures 55–57: `tokio::join!`, `tokio::spawn`,
`spawn_blocking`, dan pola scoped lock drop sebelum `.await`.
*/
pub async fn run_demo() {
    let checkpoint_reports = collect_parallel_checkpoints("CXB-ASYNC-001").await;

    for checkpoint_report in &checkpoint_reports {
        println!(
            "  [join!] [{}] {} -> {}",
            checkpoint_report.tracking_code,
            checkpoint_report.hub_name,
            checkpoint_report.status_message
        );
    }

    let manifest_digest =
        compute_manifest_digest_offloaded("CXB-ASYNC-001:JKT->SBY:2500g".to_string()).await;
    println!("  [spawn_blocking] Digest manifes FNV-1a: {manifest_digest:#018x}");

    let shared_processed_counter = Arc::new(Mutex::new(0_usize));
    let tracking_codes = vec!["CXB-TASK-101", "CXB-TASK-102", "CXB-TASK-103"];
    let mut task_handles = Vec::with_capacity(tracking_codes.len());

    for tracking_code in tracking_codes {
        let counter_clone = Arc::clone(&shared_processed_counter);
        let owned_tracking_code = tracking_code.to_string();

        let spawned_handle = tokio::spawn(async move {
            record_processed_parcel(counter_clone, owned_tracking_code).await
        });
        task_handles.push(spawned_handle);
    }

    for spawned_handle in task_handles {
        let _ = spawned_handle.await.expect("spawned task harus sukses");
    }

    let final_total = *shared_processed_counter
        .lock()
        .expect("mutex counter akhir harus valid");
    println!("  [spawn] Total paket tercatat di semua task: {final_total}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_collect_parallel_checkpoints_returns_three_hubs() {
        let checkpoint_reports = collect_parallel_checkpoints("CXB-TEST-55").await;

        assert_eq!(checkpoint_reports.len(), 3);
        assert_eq!(checkpoint_reports[0].hub_name, "Hub Jakarta Barat");
        assert_eq!(checkpoint_reports[1].hub_name, "Hub Semarang Transit");
        assert_eq!(checkpoint_reports[2].hub_name, "Hub Surabaya Timur");
    }

    #[tokio::test]
    async fn test_compute_manifest_digest_is_deterministic() {
        let first_digest = compute_manifest_digest_offloaded("CXB-MANIFEST-A".to_string()).await;
        let second_digest = compute_manifest_digest_offloaded("CXB-MANIFEST-A".to_string()).await;

        assert_eq!(first_digest, second_digest);
        assert_ne!(first_digest, 0);
    }

    #[tokio::test]
    async fn test_record_processed_parcel_increments_safely_across_tasks() {
        let shared_counter = Arc::new(Mutex::new(0_usize));
        let mut handles = Vec::new();

        for sequence_number in 1..=5 {
            let counter_clone = Arc::clone(&shared_counter);
            let tracking_code = format!("CXB-UNIT-{sequence_number}");

            handles.push(tokio::spawn(async move {
                record_processed_parcel(counter_clone, tracking_code).await
            }));
        }

        for handle in handles {
            let _ = handle.await.expect("task unit test harus selesai");
        }

        let final_count = *shared_counter.lock().expect("lock harus valid");

        assert_eq!(final_count, 5);
    }
}
