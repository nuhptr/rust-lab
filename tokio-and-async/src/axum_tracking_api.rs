use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

/**
Merepresentasikan data status pelacakan paket yang dikembalikan oleh API CXB Parcels.
*/
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ParcelTrackingResponse {
    pub tracking_code: String,
    pub destination_city: String,
    pub current_status: String,
    pub weight_grams: u32,
}

/**
Merepresentasikan respons pemeriksaan kesehatan layanan API CXB Parcels.
*/
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HealthCheckResponse {
    pub service_name: String,
    pub status: String,
    pub registered_parcels: usize,
}

/**
Kontrak repositori pelacakan paket yang sempit dan aman lintas thread (ISP & DIP)
agar handler Axum bergantung pada abstraksi, bukan struktur penyimpanan konkret.
*/
pub trait ParcelTrackingRepository: Send + Sync {
    /**
    Mencari data pelacakan paket berdasarkan kode resi CXB Parcels.
    */
    fn find_by_tracking_code(&self, tracking_code: &str) -> Option<ParcelTrackingResponse>;

    /**
    Menghitung jumlah total paket yang saat ini terdaftar di repositori.
    */
    fn count_registered_parcels(&self) -> usize;
}

/**
Implementasi repositori pelacakan paket berbasis memori menggunakan `HashMap`
untuk kebutuhan demo layanan dan pengujian cepat tanpa database eksternal.
*/
#[derive(Debug, Clone)]
pub struct InMemoryParcelRepository {
    parcel_records: HashMap<String, ParcelTrackingResponse>,
}

impl InMemoryParcelRepository {
    /**
    Membuat repositori memori yang telah diisi katalog contoh paket CXB Parcels.
    */
    pub fn with_default_catalog() -> Self {
        let mut parcel_records = HashMap::new();

        parcel_records.insert(
            "CXB-2025-001".to_string(),
            ParcelTrackingResponse {
                tracking_code: "CXB-2025-001".to_string(),
                destination_city: "Bandung".to_string(),
                current_status: "Sedang dikirim kurir".to_string(),
                weight_grams: 1_450,
            },
        );

        parcel_records.insert(
            "CXB-2025-002".to_string(),
            ParcelTrackingResponse {
                tracking_code: "CXB-2025-002".to_string(),
                destination_city: "Yogyakarta".to_string(),
                current_status: "Tiba di gudang tujuan".to_string(),
                weight_grams: 3_200,
            },
        );

        Self { parcel_records }
    }
}

impl ParcelTrackingRepository for InMemoryParcelRepository {
    fn find_by_tracking_code(&self, tracking_code: &str) -> Option<ParcelTrackingResponse> {
        self.parcel_records.get(tracking_code).cloned()
    }

    fn count_registered_parcels(&self) -> usize {
        self.parcel_records.len()
    }
}

/**
Menyimpan state bersama layanan tracking API secara thread-safe untuk seluruh handler Axum
dengan menyuntikkan abstraksi `ParcelTrackingRepository` (Dependency Inversion Principle).
*/
#[derive(Clone)]
pub struct TrackingApiState {
    pub parcel_repository: Arc<dyn ParcelTrackingRepository>,
}

impl TrackingApiState {
    /**
    Membuat `TrackingApiState` baru dengan menyuntikkan implementasi repositori paket apapun.
    */
    pub fn new(parcel_repository: Arc<dyn ParcelTrackingRepository>) -> Self {
        Self { parcel_repository }
    }
}

/**
Membangun state awal layanan dengan menyuntikkan `InMemoryParcelRepository` berkatalog contoh.
*/
pub fn build_default_tracking_state() -> TrackingApiState {
    let default_repository = Arc::new(InMemoryParcelRepository::with_default_catalog());

    TrackingApiState::new(default_repository)
}

/**
Menangani endpoint `GET /health` untuk verifikasi kesiapan layanan oleh load balancer.
*/
async fn health_check_handler(
    State(api_state): State<TrackingApiState>,
) -> Json<HealthCheckResponse> {
    Json(HealthCheckResponse {
        service_name: "cxb-parcels-tracking-api".to_string(),
        status: "ok".to_string(),
        registered_parcels: api_state.parcel_repository.count_registered_parcels(),
    })
}

/**
Menangani endpoint `GET /parcels/{tracking_code}` untuk mengambil status paket
berdasarkan kode resi atau mengembalikan `404 Not Found` bila tidak terdaftar.
*/
async fn get_parcel_status_handler(
    State(api_state): State<TrackingApiState>,
    Path(tracking_code): Path<String>,
) -> Result<Json<ParcelTrackingResponse>, StatusCode> {
    match api_state
        .parcel_repository
        .find_by_tracking_code(&tracking_code)
    {
        Some(parcel_record) => Ok(Json(parcel_record)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

/**
Merakit `Router` Axum dengan endpoint `/health` dan `/parcels/{tracking_code}`.
*/
pub fn build_tracking_router(api_state: TrackingApiState) -> Router {
    Router::new()
        .route("/health", get(health_check_handler))
        .route("/parcels/{tracking_code}", get(get_parcel_status_handler))
        .with_state(api_state)
}

/**
Menjalankan server Axum di alamat ephemeral (`127.0.0.1:0`) dengan dukungan
graceful shutdown menggunakan channel `oneshot`.
*/
pub async fn spawn_ephemeral_tracking_server(
    api_state: TrackingApiState,
) -> (SocketAddr, oneshot::Sender<()>, tokio::task::JoinHandle<()>) {
    let tcp_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind ke ephemeral port lokal harus berhasil");
    let bound_address = tcp_listener
        .local_addr()
        .expect("alamat lokal listener harus tersedia");

    let tracking_router = build_tracking_router(api_state);
    let (shutdown_sender, shutdown_receiver) = oneshot::channel::<()>();

    let server_handle = tokio::spawn(async move {
        let serve_result = axum::serve(tcp_listener, tracking_router)
            .with_graceful_shutdown(async {
                let _ = shutdown_receiver.await;
            })
            .await;

        serve_result.expect("server Axum harus berhenti secara bersih");
    });

    (bound_address, shutdown_sender, server_handle)
}

/**
Mengirim permintaan HTTP/1.1 GET sederhana melalui `TcpStream` dengan batas waktu
`tokio::time::timeout` dan mengembalikan respons HTTP mentah sebagai `String`.
*/
pub async fn send_http_get_with_timeout(
    server_address: SocketAddr,
    request_path: &str,
    timeout_duration: Duration,
) -> Result<String, String> {
    let request_future = async {
        let mut tcp_stream = TcpStream::connect(server_address)
            .await
            .map_err(|connect_error| format!("gagal terhubung ke server: {connect_error}"))?;

        let raw_request =
            format!("GET {request_path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");

        tcp_stream
            .write_all(raw_request.as_bytes())
            .await
            .map_err(|write_error| format!("gagal mengirim request HTTP: {write_error}"))?;

        let mut response_bytes = Vec::new();
        tcp_stream
            .read_to_end(&mut response_bytes)
            .await
            .map_err(|read_error| format!("gagal membaca response HTTP: {read_error}"))?;

        String::from_utf8(response_bytes)
            .map_err(|utf8_error| format!("respons bukan UTF-8 valid: {utf8_error}"))
    };

    tokio::time::timeout(timeout_duration, request_future)
        .await
        .map_err(|_elapsed| format!("permintaan ke {request_path} melewati batas waktu"))?
}

/**
Menyimulasikan panggilan downstream lambat yang dilindungi `tokio::time::timeout`
untuk memperlihatkan penanganan timeout pada layanan produksi.
*/
pub async fn fetch_with_deadline(
    operation_delay_millis: u64,
    deadline_millis: u64,
) -> Result<String, String> {
    let slow_operation = async {
        tokio::time::sleep(Duration::from_millis(operation_delay_millis)).await;

        "Respons ekspedisi mitra diterima".to_string()
    };

    match tokio::time::timeout(Duration::from_millis(deadline_millis), slow_operation).await {
        Ok(operation_output) => Ok(operation_output),
        Err(_timeout_error) => Err(format!(
            "Timeout: layanan mitra melebihi batas {deadline_millis} ms"
        )),
    }
}

/**
Menjalankan demo lengkap Lectures 58–59: server Axum di port ephemeral,
permintaan `/health` dan `/parcels/{tracking_code}`, uji timeout, dan graceful shutdown.
*/
pub async fn run_demo() {
    let api_state = build_default_tracking_state();
    let (server_address, shutdown_sender, server_handle) =
        spawn_ephemeral_tracking_server(api_state).await;

    println!("  [axum] Server berjalan sementara di http://{server_address}");

    let health_response =
        send_http_get_with_timeout(server_address, "/health", Duration::from_secs(2))
            .await
            .expect("request /health harus berhasil");
    let health_body = extract_http_body(&health_response);
    println!("  [GET /health] {health_body}");

    let parcel_response = send_http_get_with_timeout(
        server_address,
        "/parcels/CXB-2025-001",
        Duration::from_secs(2),
    )
    .await
    .expect("request /parcels/CXB-2025-001 harus berhasil");
    let parcel_body = extract_http_body(&parcel_response);
    println!("  [GET /parcels/CXB-2025-001] {parcel_body}");

    let timeout_outcome = fetch_with_deadline(80, 20).await;
    println!("  [timeout] Hasil panggilan lambat: {timeout_outcome:?}");

    let _ = shutdown_sender.send(());
    server_handle
        .await
        .expect("server task harus menyelesaikan graceful shutdown");
    println!("  [shutdown] Server Axum berhenti secara bersih via oneshot signal");
}

/**
Memisahkan bagian body JSON dari respons HTTP/1.1 mentah berdasarkan pemisah CRLF ganda.
*/
pub fn extract_http_body(raw_http_response: &str) -> &str {
    match raw_http_response.split_once("\r\n\r\n") {
        Some((_header_section, body_section)) => body_section,
        None => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_axum_health_and_parcel_endpoints_with_graceful_shutdown() {
        let api_state = build_default_tracking_state();
        let (server_address, shutdown_sender, server_handle) =
            spawn_ephemeral_tracking_server(api_state).await;

        let health_raw =
            send_http_get_with_timeout(server_address, "/health", Duration::from_secs(2))
                .await
                .expect("endpoint /health harus merespons");
        assert!(health_raw.starts_with("HTTP/1.1 200 OK"));

        let parsed_health: HealthCheckResponse =
            serde_json::from_str(extract_http_body(&health_raw))
                .expect("body /health harus berupa JSON valid");
        assert_eq!(parsed_health.status, "ok");
        assert_eq!(parsed_health.registered_parcels, 2);

        let parcel_raw = send_http_get_with_timeout(
            server_address,
            "/parcels/CXB-2025-002",
            Duration::from_secs(2),
        )
        .await
        .expect("endpoint parcel harus merespons");
        assert!(parcel_raw.starts_with("HTTP/1.1 200 OK"));

        let parsed_parcel: ParcelTrackingResponse =
            serde_json::from_str(extract_http_body(&parcel_raw))
                .expect("body parcel harus berupa JSON valid");
        assert_eq!(parsed_parcel.destination_city, "Yogyakarta");
        assert_eq!(parsed_parcel.weight_grams, 3_200);

        let missing_raw = send_http_get_with_timeout(
            server_address,
            "/parcels/CXB-UNKNOWN",
            Duration::from_secs(2),
        )
        .await
        .expect("endpoint missing parcel harus merespons 404");
        assert!(missing_raw.starts_with("HTTP/1.1 404 Not Found"));

        let _ = shutdown_sender.send(());
        server_handle
            .await
            .expect("graceful shutdown harus selesai tanpa error");
    }

    #[tokio::test]
    async fn test_fetch_with_deadline_detects_timeout_and_success() {
        let fast_outcome = fetch_with_deadline(5, 100).await;
        let slow_outcome = fetch_with_deadline(80, 15).await;

        assert!(fast_outcome.is_ok());
        assert!(slow_outcome.is_err());
    }

    /**
    Implementasi repositori stub untuk membuktikan handler Axum dapat bekerja dengan
    implementasi `ParcelTrackingRepository` alternatif (DIP & LSP) tanpa mengubah router.
    */
    struct StubParcelRepository {
        stub_parcel: ParcelTrackingResponse,
    }

    impl ParcelTrackingRepository for StubParcelRepository {
        fn find_by_tracking_code(&self, tracking_code: &str) -> Option<ParcelTrackingResponse> {
            if tracking_code == self.stub_parcel.tracking_code {
                return Some(self.stub_parcel.clone());
            }

            None
        }

        fn count_registered_parcels(&self) -> usize {
            1
        }
    }

    #[tokio::test]
    async fn test_axum_router_supports_custom_stub_repository_via_dependency_inversion() {
        let stub_repository = Arc::new(StubParcelRepository {
            stub_parcel: ParcelTrackingResponse {
                tracking_code: "CXB-STUB-999".to_string(),
                destination_city: "Surabaya".to_string(),
                current_status: "Menunggu penjemputan".to_string(),
                weight_grams: 850,
            },
        });
        let api_state = TrackingApiState::new(stub_repository);
        let (server_address, shutdown_sender, server_handle) =
            spawn_ephemeral_tracking_server(api_state).await;

        let health_raw =
            send_http_get_with_timeout(server_address, "/health", Duration::from_secs(2))
                .await
                .expect("endpoint /health dengan stub repository harus merespons");
        assert!(health_raw.starts_with("HTTP/1.1 200 OK"));

        let parsed_health: HealthCheckResponse =
            serde_json::from_str(extract_http_body(&health_raw))
                .expect("body /health harus berupa JSON valid");
        assert_eq!(parsed_health.status, "ok");
        assert_eq!(parsed_health.registered_parcels, 1);

        let parcel_raw = send_http_get_with_timeout(
            server_address,
            "/parcels/CXB-STUB-999",
            Duration::from_secs(2),
        )
        .await
        .expect("endpoint parcel stub harus merespons");
        assert!(parcel_raw.starts_with("HTTP/1.1 200 OK"));

        let parsed_parcel: ParcelTrackingResponse =
            serde_json::from_str(extract_http_body(&parcel_raw))
                .expect("body parcel stub harus berupa JSON valid");
        assert_eq!(parsed_parcel.tracking_code, "CXB-STUB-999");
        assert_eq!(parsed_parcel.destination_city, "Surabaya");
        assert_eq!(parsed_parcel.weight_grams, 850);

        let missing_raw = send_http_get_with_timeout(
            server_address,
            "/parcels/CXB-2025-001",
            Duration::from_secs(2),
        )
        .await
        .expect("kode resi di luar stub harus mengembalikan 404");
        assert!(missing_raw.starts_with("HTTP/1.1 404 Not Found"));

        let _ = shutdown_sender.send(());
        server_handle
            .await
            .expect("graceful shutdown dengan stub repository harus selesai tanpa error");
    }
}
