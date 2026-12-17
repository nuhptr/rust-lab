use std::ffi::c_int;
use std::slice;

unsafe extern "C" {
    fn abs(input_value: c_int) -> c_int;
}

/**
Membagi slice mutable berat paket menjadi dua bagian non-overlapping pada posisi
`split_index` dengan memanfaatkan raw pointer secara aman di balik safe API.
*/
pub fn split_parcel_weights_at(
    parcel_weights: &mut [u32],
    split_index: usize,
) -> Option<(&mut [u32], &mut [u32])> {
    let total_length = parcel_weights.len();

    if split_index > total_length {
        return None;
    }

    let base_pointer = parcel_weights.as_mut_ptr();
    let right_length = total_length - split_index;

    // SAFETY:
    // 1. `split_index <= total_length` telah diverifikasi di atas sehingga kedua rentang
    //    `[0..split_index)` dan `[split_index..total_length)` sepenuhnya berada di dalam
    //    alokasi slice `parcel_weights`.
    // 2. Kedua slice mutable tidak saling tumpang tindih (disjoint), sehingga aturan
    //    aliasing Rust untuk `&mut [u32]` tetap terjaga.
    // 3. `base_pointer` valid, non-null, dan ter-align untuk `u32` sepanjang lifetime
    //    borrow `parcel_weights`.
    let (left_partition, right_partition) = unsafe {
        let left_slice = slice::from_raw_parts_mut(base_pointer, split_index);
        let right_slice = slice::from_raw_parts_mut(base_pointer.add(split_index), right_length);

        (left_slice, right_slice)
    };

    Some((left_partition, right_partition))
}

/**
Menghitung selisih berat absolut antara berat terukur dan berat deklarasi
menggunakan fungsi `abs` dari pustaka standar C melalui FFI.
*/
pub fn calculate_weight_discrepancy_via_libc(
    declared_weight_grams: i32,
    measured_weight_grams: i32,
) -> i32 {
    let signed_difference = measured_weight_grams.saturating_sub(declared_weight_grams);
    let clamped_difference = if signed_difference == i32::MIN {
        i32::MAX
    } else {
        signed_difference
    };

    // SAFETY:
    // `libc::abs` menerima semua nilai `c_int` yang valid selain `c_int::MIN`
    // (yang sudah ditangani di atas agar tidak overflow di C). Fungsi ini pure
    // dan tidak menyentuh pointer atau memori eksternal.
    let absolute_difference = unsafe { abs(clamped_difference as c_int) };

    absolute_difference as i32
}

/**
Menghitung checksum integritas paket CXB Parcels dengan ABI C (`extern "C"`)
dan simbol tanpa mangling agar dapat dipanggil langsung dari kode C atau Python.
*/
#[unsafe(no_mangle)]
pub extern "C" fn cxb_parcel_checksum(weight_grams: u32, zone_code: u32) -> u32 {
    weight_grams
        .wrapping_mul(31)
        .wrapping_add(zone_code.wrapping_mul(7))
        ^ 0x5A5A
}

/**
Menjalankan demo Lectures 60–61: safe abstraction di atas raw pointer,
pemanggilan `libc::abs` via `unsafe extern "C"`, serta ekspor fungsi C ABI.
*/
pub fn run_demo() {
    let mut conveyor_weights = vec![1_200, 850, 2_400, 1_750, 950];

    if let Some((express_lane, regular_lane)) = split_parcel_weights_at(&mut conveyor_weights, 2) {
        express_lane[0] += 100;
        regular_lane[0] += 50;
        println!("  [unsafe split] Jalur ekspres: {express_lane:?}");
        println!("  [unsafe split] Jalur reguler: {regular_lane:?}");
    }

    let weight_discrepancy = calculate_weight_discrepancy_via_libc(2_500, 2_180);
    println!("  [FFI libc::abs] Selisih berat deklarasi vs aktual: {weight_discrepancy} gram");

    let exported_checksum = cxb_parcel_checksum(2_500, 14);
    println!("  [FFI export] Checksum C-ABI (2500g, zona 14): {exported_checksum:#010x}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_parcel_weights_at_valid_and_out_of_bounds() {
        let mut weights = vec![500, 1_000, 1_500, 2_000];
        let split_result = split_parcel_weights_at(&mut weights, 2);

        assert!(split_result.is_some());

        if let Some((left_slice, right_slice)) = split_result {
            left_slice[1] = 1_100;
            right_slice[0] = 1_600;
            assert_eq!(left_slice, &[500, 1_100]);
            assert_eq!(right_slice, &[1_600, 2_000]);
        }

        assert!(split_parcel_weights_at(&mut weights, 10).is_none());
    }

    #[test]
    fn test_calculate_weight_discrepancy_via_libc() {
        assert_eq!(calculate_weight_discrepancy_via_libc(1_500, 1_200), 300);
        assert_eq!(calculate_weight_discrepancy_via_libc(1_200, 1_500), 300);
        assert_eq!(calculate_weight_discrepancy_via_libc(1_000, 1_000), 0);
    }

    #[test]
    fn test_cxb_parcel_checksum_is_consistent() {
        let first_checksum = cxb_parcel_checksum(3_000, 5);
        let second_checksum = cxb_parcel_checksum(3_000, 5);
        let different_checksum = cxb_parcel_checksum(3_000, 6);

        assert_eq!(first_checksum, second_checksum);
        assert_ne!(first_checksum, different_checksum);
    }
}
