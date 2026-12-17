use std::fmt;

/**
Kesalahan parsing baris manifest CXB Parcels saat format kolom atau angka berat
tidak memenuhi spesifikasi protokol.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestParseError {
    EmptyLine,
    MissingField(&'static str),
    InvalidWeight(String),
}

impl fmt::Display for ManifestParseError {
    /**
    Menampilkan pesan error parsing manifest yang jelas untuk operator logistik.
    */
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyLine => formatter.write_str("Baris manifest kosong"),
            Self::MissingField(field_name) => {
                write!(formatter, "Kolom wajib '{field_name}' tidak ditemukan")
            }
            Self::InvalidWeight(raw_weight) => {
                write!(formatter, "Berat paket tidak valid: '{raw_weight}'")
            }
        }
    }
}

impl std::error::Error for ManifestParseError {}

/**
Entri manifest hasil parsing zero-copy yang seluruh kolom teksnya meminjam
langsung dari buffer sumber ber-lifetime `'input` tanpa alokasi `String`.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestEntry<'input> {
    pub tracking_code: &'input str,
    pub destination_city: &'input str,
    pub weight_grams: u32,
    pub service_tier: &'input str,
}

/**
Memilih kode resi yang lebih panjang di antara dua irisan string sambil
menjaga keterikatan lifetime `'input` agar referensi keluaran selalu valid.
*/
pub fn select_longer_tracking_code<'input>(
    first_code: &'input str,
    second_code: &'input str,
) -> &'input str {
    if first_code.len() >= second_code.len() {
        first_code
    } else {
        second_code
    }
}

/**
Mem-parsing satu baris manifest berformat `TRACKING_CODE|DESTINATION|WEIGHT_GRAMS|TIER`
secara zero-copy sehingga seluruh irisan teks meminjam langsung dari `raw_line`.
*/
pub fn parse_manifest_line<'input>(
    raw_line: &'input str,
) -> Result<ManifestEntry<'input>, ManifestParseError> {
    let trimmed_line = raw_line.trim();

    if trimmed_line.is_empty() {
        return Err(ManifestParseError::EmptyLine);
    }

    let mut columns = trimmed_line.split('|');

    let tracking_code = columns
        .next()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(ManifestParseError::MissingField("tracking_code"))?;

    let destination_city = columns
        .next()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(ManifestParseError::MissingField("destination_city"))?;

    let raw_weight = columns
        .next()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(ManifestParseError::MissingField("weight_grams"))?;

    let service_tier = columns
        .next()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(ManifestParseError::MissingField("service_tier"))?;

    let weight_grams = raw_weight
        .parse::<u32>()
        .map_err(|_| ManifestParseError::InvalidWeight(raw_weight.to_string()))?;

    Ok(ManifestEntry {
        tracking_code,
        destination_city,
        weight_grams,
        service_tier,
    })
}

/**
Parser dokumen manifest multi-baris yang menyimpan referensi ke teks manifest
sumber selama lifetime `'input` dan menghasilkan daftar `ManifestEntry<'input>`.
*/
pub struct ManifestBatchParser<'input> {
    raw_manifest: &'input str,
}

impl<'input> ManifestBatchParser<'input> {
    /**
    Membuat parser batch manifest dari buffer teks mentah yang sudah dimuat.
    */
    pub fn new(raw_manifest: &'input str) -> Self {
        Self { raw_manifest }
    }

    /**
    Mem-parsing seluruh baris non-kosong pada manifest sumber secara zero-copy.
    */
    pub fn parse_all(&self) -> Result<Vec<ManifestEntry<'input>>, ManifestParseError> {
        let mut parsed_entries = Vec::new();

        for raw_line in self.raw_manifest.lines() {
            if raw_line.trim().is_empty() {
                continue;
            }

            let entry = parse_manifest_line(raw_line)?;
            parsed_entries.push(entry);
        }

        Ok(parsed_entries)
    }
}

/**
Mendemonstrasikan anotasi lifetime eksplisit dan zero-copy manifest parsing
pada dokumen pengiriman multi-baris CXB Parcels.
*/
pub fn run_demo() {
    let chosen_code = select_longer_tracking_code("CXB-01", "CXB-2026-EXPRESS-099");
    println!("Kode resi terpanjang: {chosen_code}");

    let manifest_document = "\
CXB-2026-001|Bandung|1250|EXPRESS
CXB-2026-002|Yogyakarta|850|REGULAR
CXB-2026-003|Makassar|3400|CARGO
";

    let parser = ManifestBatchParser::new(manifest_document);

    match parser.parse_all() {
        Ok(entries) => {
            println!(
                "Berhasil mem-parsing {} entri manifest (zero-copy):",
                entries.len()
            );

            for entry in entries {
                println!(
                    "  - {} -> {} ({}g, tier {})",
                    entry.tracking_code,
                    entry.destination_city,
                    entry.weight_grams,
                    entry.service_tier
                );
            }
        }
        Err(error) => {
            println!("Gagal mem-parsing manifest: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_longer_tracking_code_with_shared_lifetime() {
        let short_code = String::from("CXB-10");
        let long_code = String::from("CXB-2026-0010");

        let selected = select_longer_tracking_code(&short_code, &long_code);

        assert_eq!(selected, "CXB-2026-0010");
    }

    #[test]
    fn parses_manifest_line_without_copying_string_slices() {
        let raw_line = "CXB-900|Surabaya|2100|EXPRESS";
        let entry = parse_manifest_line(raw_line).expect("baris manifest harus valid");

        assert_eq!(entry.tracking_code, "CXB-900");
        assert_eq!(entry.destination_city, "Surabaya");
        assert_eq!(entry.weight_grams, 2_100);
        assert_eq!(entry.service_tier, "EXPRESS");

        let base_address = raw_line.as_ptr() as usize;
        let tracking_address = entry.tracking_code.as_ptr() as usize;

        assert_eq!(tracking_address, base_address);
    }

    #[test]
    fn reports_structured_errors_on_malformed_manifest_lines() {
        assert_eq!(
            parse_manifest_line("   "),
            Err(ManifestParseError::EmptyLine)
        );
        assert_eq!(
            parse_manifest_line("CXB-901|Medan"),
            Err(ManifestParseError::MissingField("weight_grams"))
        );
        assert_eq!(
            parse_manifest_line("CXB-901|Medan|berat|EXPRESS"),
            Err(ManifestParseError::InvalidWeight(String::from("berat")))
        );
    }

    #[test]
    fn parses_multi_line_manifest_batch() {
        let manifest_text = "\nCXB-1|Solo|500|REGULAR\nCXB-2|Bali|1500|EXPRESS\n";
        let parser = ManifestBatchParser::new(manifest_text);
        let entries = parser.parse_all().expect("batch manifest harus valid");

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].destination_city, "Bali");
    }
}
