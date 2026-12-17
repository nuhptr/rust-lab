use std::hint::black_box;
use std::time::{Duration, Instant};

/**
Menyimpan hasil perbandingan waktu eksekusi dan total kalkulasi antara pendekatan
alokasi naif dan pendekatan yang telah dioptimasi.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptimizationBenchmarkSummary {
    pub parcel_count: usize,
    pub naive_total_weight: u64,
    pub optimized_total_weight: u64,
    pub naive_duration: Duration,
    pub preallocated_duration: Duration,
    pub zero_allocation_duration: Duration,
}

/**
Membangun sampel daftar label berat paket berformat `"CXB-0001:1250"`
dengan kapasitas awal yang sudah dialokasikan untuk kebutuhan benchmark.
*/
pub fn generate_parcel_weight_records(record_count: usize) -> Vec<String> {
    let mut records = Vec::with_capacity(record_count);

    for sequence_number in 0..record_count {
        let weight_grams = 500 + ((sequence_number * 137) % 4_500);
        records.push(format!("CXB-{sequence_number:06}:{weight_grams}"));
    }

    records
}

/**
Memproses daftar berat paket secara naif: membuat `Vec::new()` tanpa kapasitas awal
dan mengalokasikan `String` baru untuk setiap record sebelum menjumlahkan beratnya.
*/
pub fn sum_heavy_parcels_naive(records: &[String], minimum_weight_grams: u64) -> u64 {
    let mut extracted_weights: Vec<u64> = Vec::new();

    for record_line in records {
        let owned_parts: Vec<String> = record_line
            .split(':')
            .map(|segment| segment.to_string())
            .collect();

        let heavy_weight = owned_parts
            .get(1)
            .and_then(|weight_text| weight_text.parse::<u64>().ok())
            .filter(|parsed_weight| *parsed_weight >= minimum_weight_grams);

        if let Some(parsed_weight) = heavy_weight {
            extracted_weights.push(parsed_weight);
        }
    }

    extracted_weights.iter().sum()
}

/**
Memproses daftar berat paket dengan pra-alokasi `Vec::with_capacity` dan
parsing slice `&str` tanpa alokasi `String` per baris.
*/
pub fn sum_heavy_parcels_preallocated(records: &[String], minimum_weight_grams: u64) -> u64 {
    let mut extracted_weights: Vec<u64> = Vec::with_capacity(records.len());

    for record_line in records {
        let heavy_weight = record_line
            .split_once(':')
            .and_then(|(_tracking_slice, weight_slice)| weight_slice.parse::<u64>().ok())
            .filter(|parsed_weight| *parsed_weight >= minimum_weight_grams);

        if let Some(parsed_weight) = heavy_weight {
            extracted_weights.push(parsed_weight);
        }
    }

    extracted_weights.iter().sum()
}

/**
Menjumlahkan berat paket di atas ambang batas secara *zero-allocation*
langsung di atas slice `&str` tanpa membuat `Vec` perantara sama sekali.
*/
pub fn sum_heavy_parcels_zero_allocation(records: &[String], minimum_weight_grams: u64) -> u64 {
    records
        .iter()
        .filter_map(|record_line| {
            let (_tracking_slice, weight_slice) = record_line.split_once(':')?;
            let parsed_weight = weight_slice.parse::<u64>().ok()?;

            if parsed_weight >= minimum_weight_grams {
                Some(parsed_weight)
            } else {
                None
            }
        })
        .sum()
}

/**
Menjalankan mikro-benchmark deterministik untuk membandingkan ketiga pendekatan
pemrosesan data berat paket menggunakan `std::time::Instant` dan `black_box`.
*/
pub fn benchmark_parcel_scanning(
    record_count: usize,
    minimum_weight_grams: u64,
) -> OptimizationBenchmarkSummary {
    let records = generate_parcel_weight_records(record_count);

    let naive_start = Instant::now();
    let naive_total_weight =
        sum_heavy_parcels_naive(black_box(&records), black_box(minimum_weight_grams));
    let naive_duration = naive_start.elapsed();

    let preallocated_start = Instant::now();
    let preallocated_total_weight =
        sum_heavy_parcels_preallocated(black_box(&records), black_box(minimum_weight_grams));
    let preallocated_duration = preallocated_start.elapsed();

    let zero_alloc_start = Instant::now();
    let zero_alloc_total_weight =
        sum_heavy_parcels_zero_allocation(black_box(&records), black_box(minimum_weight_grams));
    let zero_allocation_duration = zero_alloc_start.elapsed();

    assert_eq!(naive_total_weight, preallocated_total_weight);
    assert_eq!(naive_total_weight, zero_alloc_total_weight);

    OptimizationBenchmarkSummary {
        parcel_count: record_count,
        naive_total_weight,
        optimized_total_weight: zero_alloc_total_weight,
        naive_duration,
        preallocated_duration,
        zero_allocation_duration,
    }
}

/**
Menjalankan demo Lecture 64: membandingkan durasi eksekusi pemrosesan naif,
pra-alokasi `Vec::with_capacity`, dan zero-allocation scanning.
*/
pub fn run_demo() {
    let summary = benchmark_parcel_scanning(10_000, 2_000);

    println!(
        "  [benchmark] Memindai {} paket (naive: {}g, optimized: {}g)",
        summary.parcel_count, summary.naive_total_weight, summary.optimized_total_weight
    );
    println!("  [naive alloc]      {:?}", summary.naive_duration);
    println!("  [with_capacity]    {:?}", summary.preallocated_duration);
    println!(
        "  [zero-allocation]  {:?}",
        summary.zero_allocation_duration
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_scanning_strategies_produce_identical_totals() {
        let sample_records = vec![
            "CXB-000001:1500".to_string(),
            "CXB-000002:2500".to_string(),
            "CXB-000003:3200".to_string(),
            "CXB-000004:invalid".to_string(),
        ];

        let naive_total = sum_heavy_parcels_naive(&sample_records, 2_000);
        let preallocated_total = sum_heavy_parcels_preallocated(&sample_records, 2_000);
        let zero_alloc_total = sum_heavy_parcels_zero_allocation(&sample_records, 2_000);

        assert_eq!(naive_total, 5_700);
        assert_eq!(preallocated_total, 5_700);
        assert_eq!(zero_alloc_total, 5_700);
    }

    #[test]
    fn test_benchmark_parcel_scanning_runs_cleanly() {
        let summary = benchmark_parcel_scanning(500, 1_500);

        assert_eq!(summary.parcel_count, 500);
        assert_eq!(summary.naive_total_weight, summary.optimized_total_weight);
        assert!(summary.optimized_total_weight > 0);
    }
}
