use std::borrow::Cow;
use std::fmt;
use std::ops::Deref;

/**
Newtype pembungkus kode resi CXB Parcels yang menyediakan deref coercion ke `&str`
serta implementasi `AsRef<str>` untuk interoperabilitas fungsi string.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackingCode(String);

impl TrackingCode {
    /**
    Membuat instance `TrackingCode` baru dari teks kode resi.
    */
    pub fn new(raw_code: impl Into<String>) -> Self {
        Self(raw_code.into())
    }
}

impl Deref for TrackingCode {
    type Target = str;

    /**
    Mengekspos irisan `&str` internal agar `TrackingCode` dapat memakai seluruh
    metode string standar secara transparan melalui deref coercion.
    */
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AsRef<str> for TrackingCode {
    /**
    Menyediakan referensi `&str` bagi fungsi generik yang menerima `AsRef<str>`.
    */
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TrackingCode {
    /**
    Menampilkan teks kode resi secara langsung tanpa pembungkus debug.
    */
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/**
Memeriksa apakah tujuan atau kode layanan termasuk jalur ekspres menggunakan
parameter generik `AsRef<str>` sehingga menerima `&str`, `String`, maupun `TrackingCode`.
*/
pub fn is_express_route<Text: AsRef<str>>(route_identifier: Text) -> bool {
    let normalized = route_identifier.as_ref();

    normalized.starts_with("EXP-") || normalized.ends_with("-EXPRESS")
}

/**
Membersihkan label paket CXB Parcels tanpa alokasi memori tambahan (`Cow::Borrowed`)
apabila label sudah rapi, dan hanya mengalokasikan `String` baru (`Cow::Owned`)
jika ditemukan spasi tepi atau karakter garis bawah (`_`).
*/
pub fn sanitize_parcel_label<'label>(raw_label: &'label str) -> Cow<'label, str> {
    let trimmed = raw_label.trim();
    let needs_replacement = trimmed.contains('_');
    let needs_trimming = trimmed.len() != raw_label.len();

    if !needs_replacement && !needs_trimming {
        return Cow::Borrowed(raw_label);
    }

    let cleaned = trimmed.replace('_', "-");

    Cow::Owned(cleaned)
}

/**
Kontrak abstrak kanal notifikasi kurir CXB Parcels yang dirancang untuk
dynamic dispatch melalui trait object (`Box<dyn CourierNotifier>`).
*/
pub trait CourierNotifier {
    /**
    Mengembalikan nama kanal notifikasi (misalnya `SMS` atau `Webhook`).
    */
    fn channel_name(&self) -> &'static str;

    /**
    Mengirim pesan status paket ke penerima dan mengembalikan log konfirmasi.
    */
    fn notify(&self, tracking_code: &str, message: &str) -> String;
}

/**
Implementasi notifikasi berbasis SMS gateway untuk pembaruan status ke pelanggan.
*/
pub struct SmsNotifier {
    gateway_name: String,
}

impl SmsNotifier {
    /**
    Membuat notifier SMS baru dengan nama gateway penyedia tertentu.
    */
    pub fn new(gateway_name: impl Into<String>) -> Self {
        Self {
            gateway_name: gateway_name.into(),
        }
    }
}

impl CourierNotifier for SmsNotifier {
    /**
    Mengembalikan nama kanal `SMS`.
    */
    fn channel_name(&self) -> &'static str {
        "SMS"
    }

    /**
    Memformat payload pengiriman SMS melalui gateway yang dikonfigurasi.
    */
    fn notify(&self, tracking_code: &str, message: &str) -> String {
        format!(
            "[SMS via {}] Resi {}: {}",
            self.gateway_name, tracking_code, message
        )
    }
}

/**
Implementasi notifikasi berbasis HTTP webhook untuk integrasi sistem merchant.
*/
pub struct WebhookNotifier {
    endpoint_url: String,
}

impl WebhookNotifier {
    /**
    Membuat notifier webhook baru dengan alamat endpoint tujuan.
    */
    pub fn new(endpoint_url: impl Into<String>) -> Self {
        Self {
            endpoint_url: endpoint_url.into(),
        }
    }
}

impl CourierNotifier for WebhookNotifier {
    /**
    Mengembalikan nama kanal `Webhook`.
    */
    fn channel_name(&self) -> &'static str {
        "Webhook"
    }

    /**
    Memformat payload webhook untuk event pelacakan paket.
    */
    fn notify(&self, tracking_code: &str, message: &str) -> String {
        format!(
            "[Webhook -> {}] Resi {}: {}",
            self.endpoint_url, tracking_code, message
        )
    }
}

/**
Menyiarkan satu event pelacakan paket ke seluruh kanal notifikasi heterogen
menggunakan dynamic dispatch pada slice `Box<dyn CourierNotifier>`.
*/
pub fn broadcast_parcel_event(
    notifiers: &[Box<dyn CourierNotifier>],
    tracking_code: &str,
    message: &str,
) -> Vec<String> {
    notifiers
        .iter()
        .map(|notifier| notifier.notify(tracking_code, message))
        .collect()
}

/**
Mendemonstrasikan `Deref`, `AsRef<str>`, `Cow<'label, str>`, serta koleksi
trait object `Box<dyn CourierNotifier>` dalam alur notifikasi CXB Parcels.
*/
pub fn run_demo() {
    let express_code = TrackingCode::new("EXP-CXB-901");
    let clean_label = sanitize_parcel_label("FRAGILE-GLASS");
    let dirty_label = sanitize_parcel_label("  keep_upright_box  ");

    println!(
        "Kode {express_code} (panjang via Deref: {}, rute ekspres via AsRef: {})",
        express_code.len(),
        is_express_route(&express_code)
    );
    println!(
        "Sanitasi label bersih -> '{}' (borrowed: {})",
        clean_label,
        matches!(clean_label, Cow::Borrowed(_))
    );
    println!(
        "Sanitasi label kotor  -> '{}' (owned: {})",
        dirty_label,
        matches!(dirty_label, Cow::Owned(_))
    );

    let notifiers: Vec<Box<dyn CourierNotifier>> = vec![
        Box::new(SmsNotifier::new("NusantaraSMS")),
        Box::new(WebhookNotifier::new("https://merchant.cxb.local/hooks")),
    ];

    let delivery_logs =
        broadcast_parcel_event(&notifiers, &express_code, "Paket tiba di hub tujuan");

    for (notifier, log_entry) in notifiers.iter().zip(delivery_logs.iter()) {
        println!("  [{}] {log_entry}", notifier.channel_name());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_deref_coercion_and_as_ref() {
        let code = TrackingCode::new("EXP-JKT-01");

        assert!(code.starts_with("EXP-"));
        assert!(is_express_route(&code));
        assert!(is_express_route("BDG-EXPRESS"));
        assert!(!is_express_route(String::from("REG-SBY-02")));
    }

    #[test]
    fn avoids_allocation_for_clean_labels_with_cow() {
        let clean = sanitize_parcel_label("DRY-CARGO");
        let modified = sanitize_parcel_label("  cold_chain_item ");

        assert!(matches!(clean, Cow::Borrowed("DRY-CARGO")));
        assert!(matches!(modified, Cow::Owned(_)));
        assert_eq!(modified, "cold-chain-item");
    }

    #[test]
    fn dispatches_dynamically_across_heterogeneous_notifiers() {
        let notifiers: Vec<Box<dyn CourierNotifier>> = vec![
            Box::new(SmsNotifier::new("AlphaSMS")),
            Box::new(WebhookNotifier::new("https://hook.test")),
        ];

        let logs = broadcast_parcel_event(&notifiers, "CXB-777", "Diserahkan ke kurir");

        assert_eq!(logs.len(), 2);
        assert!(logs[0].contains("AlphaSMS"));
        assert!(logs[1].contains("https://hook.test"));
    }
}
