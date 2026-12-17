/**
 * Memodelkan siklus hidup status pengiriman paket CXB Parcels sebagai `enum` berdata
 * sehingga setiap varian hanya membawa informasi yang relevan dengan tahapnya.
 */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeliveryStatus {
    Registered {
        depot_code: String,
    },
    InTransit {
        current_hub: String,
        estimated_hours: u16,
    },
    OutForDelivery {
        courier_name: String,
    },
    Delivered {
        recipient_name: String,
        signed_at_epoch: u64,
    },
    DeliveryFailed {
        reason: String,
        retry_attempts: u8,
    },
}

/**
 * Menyusun pesan pelacakan ramah pelanggan menggunakan `match` yang *exhaustive*
 * atas seluruh kemungkinan varian `DeliveryStatus`.
 */
pub fn format_status_message(status: &DeliveryStatus) -> String {
    match status {
        DeliveryStatus::Registered { depot_code } => {
            format!("Paket terdaftar di depot asal {depot_code}")
        }
        DeliveryStatus::InTransit {
            current_hub,
            estimated_hours,
        } => {
            format!("Dalam perjalanan melalui hub {current_hub} (estimasi {estimated_hours} jam)")
        }
        DeliveryStatus::OutForDelivery { courier_name } => {
            format!("Sedang diantar kurir {courier_name}")
        }
        DeliveryStatus::Delivered {
            recipient_name,
            signed_at_epoch,
        } => {
            format!("Terkirim kepada {recipient_name} (timestamp: {signed_at_epoch})")
        }
        DeliveryStatus::DeliveryFailed {
            reason,
            retry_attempts,
        } => {
            format!("Pengantaran gagal ({reason}); percobaan ulang ke-{retry_attempts}")
        }
    }
}

/**
 * Memeriksa apakah status paket saat ini membutuhkan penjadwalan ulang otomatis
 * menggunakan `if let` karena kita hanya tertarik pada varian `DeliveryFailed`.
 */
pub fn should_schedule_retry(status: &DeliveryStatus, max_retries: u8) -> bool {
    if let DeliveryStatus::DeliveryFailed { retry_attempts, .. } = status {
        return *retry_attempts < max_retries;
    }

    false
}

/**
 * Menghasilkan bukti tanda terima serah terima (*proof of delivery*) menggunakan
 * pola `let ... else` agar jalur utama tetap datar dan mudah dibaca.
 */
pub fn build_delivery_receipt(
    tracking_code: &str,
    status: &DeliveryStatus,
) -> Result<String, String> {
    let DeliveryStatus::Delivered {
        recipient_name,
        signed_at_epoch,
    } = status
    else {
        return Err(format!(
            "Resi {tracking_code} belum berstatus Delivered sehingga tanda terima belum tersedia"
        ));
    };

    Ok(format!(
        "POD[{tracking_code}] diterima oleh {recipient_name} pada epoch {signed_at_epoch}"
    ))
}

/**
 * Menjalankan demonstrasi Kuliah 22–23 mengenai `enum` berdata serta pencocokan pola
 * menggunakan `match`, `if let`, dan `let ... else`.
 */
pub fn run_demo() {
    let status_timeline = [
        DeliveryStatus::Registered {
            depot_code: String::from("DEPOT-JKT-01"),
        },
        DeliveryStatus::InTransit {
            current_hub: String::from("HUB-SMG"),
            estimated_hours: 6,
        },
        DeliveryStatus::OutForDelivery {
            courier_name: String::from("Raka Pratama"),
        },
        DeliveryStatus::DeliveryFailed {
            reason: String::from("Penerima tidak di tempat"),
            retry_attempts: 1,
        },
        DeliveryStatus::Delivered {
            recipient_name: String::from("Dewi Lestari"),
            signed_at_epoch: 1_735_000_200,
        },
    ];

    for current_status in &status_timeline {
        println!("  - {}", format_status_message(current_status));
    }

    let failed_status = &status_timeline[3];
    let delivered_status = &status_timeline[4];

    println!(
        "Perlu jadwal ulang untuk status gagal (batas 3)? {}",
        should_schedule_retry(failed_status, 3)
    );
    println!(
        "Bukti serah terima (gagal): {:?}",
        build_delivery_receipt("CXB-SBY-5501", failed_status)
    );
    println!(
        "Bukti serah terima (sukses): {:?}",
        build_delivery_receipt("CXB-SBY-5501", delivered_status)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan `format_status_message` memformat setiap varian dengan informasi yang tepat.
     */
    #[test]
    fn format_status_message_covers_variants() {
        let transit_status = DeliveryStatus::InTransit {
            current_hub: String::from("HUB-BDG"),
            estimated_hours: 4,
        };
        let rendered = format_status_message(&transit_status);

        assert!(rendered.contains("HUB-BDG"));
        assert!(rendered.contains("4 jam"));
    }

    /**
     * Memastikan `if let` hanya menyetujui penjadwalan ulang jika varian gagal masih di bawah batas.
     */
    #[test]
    fn should_schedule_retry_respects_attempt_limit() {
        let first_failure = DeliveryStatus::DeliveryFailed {
            reason: String::from("Alamat tutup"),
            retry_attempts: 1,
        };
        let exhausted_failure = DeliveryStatus::DeliveryFailed {
            reason: String::from("Alamat tutup"),
            retry_attempts: 3,
        };
        let registered = DeliveryStatus::Registered {
            depot_code: String::from("DEPOT-01"),
        };

        assert!(should_schedule_retry(&first_failure, 3));
        assert!(!should_schedule_retry(&exhausted_failure, 3));
        assert!(!should_schedule_retry(&registered, 3));
    }

    /**
     * Memastikan `let ... else` mengembalikan tanda terima hanya pada varian `Delivered`.
     */
    #[test]
    fn build_delivery_receipt_requires_delivered_status() {
        let delivered = DeliveryStatus::Delivered {
            recipient_name: String::from("Sari"),
            signed_at_epoch: 1_700_000_000,
        };
        let in_transit = DeliveryStatus::InTransit {
            current_hub: String::from("HUB-JKT"),
            estimated_hours: 2,
        };

        assert_eq!(
            build_delivery_receipt("CXB-001", &delivered),
            Ok(String::from(
                "POD[CXB-001] diterima oleh Sari pada epoch 1700000000"
            ))
        );
        assert!(build_delivery_receipt("CXB-001", &in_transit).is_err());
    }
}
