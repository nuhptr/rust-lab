/**
 * Submodul privat untuk validasi format internal domain CXB Parcels.
 * Menggunakan visibilitas `pub(super)` agar hanya dapat dipanggil oleh modul induk `domain`.
 */
mod validation {
    /**
     * Membersihkan spasi dan memvalidasi bahwa kode resi memiliki awalan `"CXB-"`
     * serta panjang karakter yang memadai.
     */
    pub(super) fn sanitize_tracking_code(raw_code: &str) -> Result<String, String> {
        let normalized = raw_code.trim().to_uppercase();

        if !normalized.starts_with("CXB-") || normalized.len() < 7 {
            return Err(format!(
                "Kode resi '{raw_code}' tidak valid: harus diawali 'CXB-' (minimal 7 karakter)"
            ));
        }

        Ok(normalized)
    }
}

/**
 * Daftar hub regional resmi di jaringan distribusi CXB Parcels.
 */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionHub {
    Jakarta,
    Bandung,
    Surabaya,
    Makassar,
}

impl RegionHub {
    /**
     * Mengembalikan kode singkat resmi hub untuk keperluan label dan manifes.
     */
    pub fn hub_code(self) -> &'static str {
        match self {
            Self::Jakarta => "JKT",
            Self::Bandung => "BDG",
            Self::Surabaya => "SUB",
            Self::Makassar => "UPG",
        }
    }

    /**
     * Mengembalikan indeks zona geografis internal (`pub(crate)`) untuk perhitungan jarak
     * di modul `routing` tanpa mengekspos detail kalkulasi ke pemanggil eksternal.
     */
    pub(crate) fn zone_index(self) -> u8 {
        match self {
            Self::Jakarta => 1,
            Self::Bandung => 2,
            Self::Surabaya => 4,
            Self::Makassar => 7,
        }
    }
}

/**
 * Pesanan pengiriman paket CXB Parcels dengan field privat untuk menjaga invarian domain
 * (kode resi tervalidasi dan berat selalu positif).
 */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParcelOrder {
    tracking_code: String,
    origin_hub: RegionHub,
    destination_hub: RegionHub,
    weight_grams: u32,
    internal_priority_score: u8,
}

impl ParcelOrder {
    /**
     * Membangun `ParcelOrder` tervalidasi. Mengembalikan `Err` jika kode resi tidak valid
     * atau berat paket bernilai nol.
     */
    pub fn new(
        raw_tracking_code: &str,
        origin_hub: RegionHub,
        destination_hub: RegionHub,
        weight_grams: u32,
    ) -> Result<Self, String> {
        let tracking_code = validation::sanitize_tracking_code(raw_tracking_code)?;

        if weight_grams == 0 {
            return Err(String::from("Berat paket harus lebih besar dari 0 gram"));
        }

        let internal_priority_score = if weight_grams <= 2_000 { 2 } else { 1 };

        Ok(Self {
            tracking_code,
            origin_hub,
            destination_hub,
            weight_grams,
            internal_priority_score,
        })
    }

    /**
     * Mengembalikan kode resi yang telah dinormalisasi.
     */
    pub fn tracking_code(&self) -> &str {
        &self.tracking_code
    }

    /**
     * Mengembalikan hub asal pengiriman paket.
     */
    pub fn origin_hub(&self) -> RegionHub {
        self.origin_hub
    }

    /**
     * Mengembalikan hub tujuan pengiriman paket.
     */
    pub fn destination_hub(&self) -> RegionHub {
        self.destination_hub
    }

    /**
     * Mengembalikan berat paket dalam satuan gram.
     */
    pub fn weight_grams(&self) -> u32 {
        self.weight_grams
    }

    /**
     * Mengembalikan skor prioritas operasional internal yang hanya boleh diakses
     * oleh modul lain di dalam crate yang sama (`pub(crate)`).
     */
    pub(crate) fn priority_score(&self) -> u8 {
        self.internal_priority_score
    }
}

/**
 * Rencana pengiriman final hasil pemrosesan mesin routing CXB Parcels.
 */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DispatchPlan {
    pub tracking_code: String,
    pub route_summary: String,
    pub estimated_hours: u16,
    pub total_cost_rupiah: u32,
}
