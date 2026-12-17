use std::io::{BufRead, Cursor};

/**
 * Makro deklaratif untuk memformat baris log operasional CXB Parcels dengan
 * tag layanan yang seragam saat kompilasi.
 */
macro_rules! format_cxb_log {
    ($service_name:expr, $message:expr) => {
        format!("[CXB::{}] {}", $service_name, $message)
    };
    ($service_name:expr, $parcel_code:expr, $message:expr) => {
        format!("[CXB::{}][{}] {}", $service_name, $parcel_code, $message)
    };
}

/**
 * Menghitung total tarif akhir dengan memisahkan *statement* persiapan dan
 * *expression* nilai balik di akhir fungsi tanpa titik koma.
 */
pub fn calculate_total_with_insurance(base_fee_idr: u64, is_insured: bool) -> u64 {
    let insurance_surcharge = if is_insured { 5_000 } else { 0 };

    base_fee_idr + insurance_surcharge
}

/**
 * Membaca dan mem-parsing baris input pesanan paket dari pembaca generik `BufRead`
 * (format: `KODE_RESI,BERAT_GRAM`). Menerima `BufRead` memungkinkan fungsi diuji
 * menggunakan `Cursor` tanpa memblokir `stdin`.
 */
pub fn read_parcel_submission<ReaderType: BufRead>(
    input_reader: &mut ReaderType,
) -> Result<(String, u32), String> {
    let mut raw_line = String::new();
    let bytes_read = input_reader
        .read_line(&mut raw_line)
        .map_err(|io_error| format!("Gagal membaca aliran input: {io_error}"))?;

    if bytes_read == 0 {
        return Err("Input kosong: tidak ada baris pesanan paket".to_string());
    }

    let trimmed_line = raw_line.trim();
    let mut fields = trimmed_line.split(',');
    let tracking_code = fields
        .next()
        .map(str::trim)
        .filter(|candidate| !candidate.is_empty())
        .ok_or_else(|| "Kode resi tidak boleh kosong".to_string())?;
    let raw_weight = fields
        .next()
        .map(str::trim)
        .ok_or_else(|| "Format harus 'KODE_RESI,BERAT_GRAM'".to_string())?;
    let weight_grams: u32 = raw_weight
        .parse()
        .map_err(|parse_error| format!("Berat '{raw_weight}' bukan angka valid: {parse_error}"))?;

    Ok((tracking_code.to_string(), weight_grams))
}

/**
 * Menjalankan demonstrasi Kuliah 11–12 mengenai fungsi, ekspresi, makro deklaratif,
 * dan pembacaan input pengguna tersimulasi melalui `std::io::Cursor`.
 */
pub fn run_demo() {
    let total_fee = calculate_total_with_insurance(24_000, true);
    let summary_log = format_cxb_log!("BILLING", "Total tarif dengan asuransi siap ditagihkan");
    let parcel_log = format_cxb_log!(
        "INTAKE",
        "CXB-JKT-8821",
        format!("Tarif akhir Rp{total_fee}")
    );
    println!("{summary_log}");
    println!("{parcel_log}");

    let simulated_input = b"CXB-BDG-4410, 3250\n";
    let mut cursor_reader = Cursor::new(simulated_input);

    match read_parcel_submission(&mut cursor_reader) {
        Ok((tracking_code, weight_grams)) => {
            println!(
                "Input tersimulasi berhasil diparsing -> resi: {tracking_code}, berat: {weight_grams}g"
            );
        }
        Err(error_message) => {
            println!("Input tersimulasi ditolak: {error_message}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan perhitungan tarif menambahkan biaya asuransi hanya jika aktif.
     */
    #[test]
    fn calculate_total_with_insurance_applies_surcharge_correctly() {
        assert_eq!(calculate_total_with_insurance(12_000, false), 12_000);
        assert_eq!(calculate_total_with_insurance(12_000, true), 17_000);
    }

    /**
     * Memastikan makro `format_cxb_log!` mendukung dua maupun tiga argumen.
     */
    #[test]
    fn format_cxb_log_macro_supports_both_arms() {
        assert_eq!(
            format_cxb_log!("GATE", "Gerbang dibuka"),
            "[CXB::GATE] Gerbang dibuka"
        );
        assert_eq!(
            format_cxb_log!("GATE", "CXB-001", "Paket dipindai"),
            "[CXB::GATE][CXB-001] Paket dipindai"
        );
    }

    /**
     * Memastikan pembacaan input lewat `Cursor` mem-parsing input valid dan menolak
     * format yang rusak atau kosong.
     */
    #[test]
    fn read_parcel_submission_parses_valid_and_rejects_invalid_input() {
        let mut valid_cursor = Cursor::new(b"CXB-SBY-9001, 1750\n");
        let parsed_result = read_parcel_submission(&mut valid_cursor);
        assert_eq!(parsed_result, Ok(("CXB-SBY-9001".to_string(), 1_750)));

        let mut invalid_weight_cursor = Cursor::new(b"CXB-SBY-9001, bukan_angka\n");
        assert!(read_parcel_submission(&mut invalid_weight_cursor).is_err());

        let mut empty_cursor = Cursor::new(b"");
        assert!(read_parcel_submission(&mut empty_cursor).is_err());
    }
}
