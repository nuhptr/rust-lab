use library_workspaces::{
    ExpressRoutePolicy, ParcelOrder, RegionHub, SameDayRoutePolicy, StandardRoutePolicy,
    dispatch_batch_orders, plan_shipment_route,
};

/**
 * Menjalankan demonstrasi Kuliah 34 tentang enkapsulasi modul dan visibilitas
 * melalui konstruktor tervalidasi milik `library_workspaces`.
 */
fn run_privacy_and_validation_demo() {
    let candidate_inputs = [
        ("cxb-9101", RegionHub::Jakarta, RegionHub::Bandung, 1_200),
        ("BAD-99", RegionHub::Jakarta, RegionHub::Surabaya, 1_000),
        ("CXB-9102", RegionHub::Bandung, RegionHub::Makassar, 0),
    ];

    for (raw_code, origin_hub, destination_hub, weight_grams) in candidate_inputs {
        match ParcelOrder::new(raw_code, origin_hub, destination_hub, weight_grams) {
            Ok(parcel_order) => {
                println!(
                    "  Valid: {} ({} -> {}, {}g)",
                    parcel_order.tracking_code(),
                    parcel_order.origin_hub().hub_code(),
                    parcel_order.destination_hub().hub_code(),
                    parcel_order.weight_grams()
                );
            }
            Err(validation_error) => {
                println!("  Ditolak: {validation_error}");
            }
        }
    }
}

/**
 * Menjalankan demonstrasi Kuliah 35 tentang pemisahan Library Crate (`lib.rs`)
 * dan Binary Crate (`main.rs`) dengan menyuntikkan berbagai `RoutePolicy` (OCP & DIP)
 * melalui API publik hasil `pub use`.
 */
fn run_library_facade_demo() {
    let orders = vec![
        ParcelOrder::new("CXB-9201", RegionHub::Jakarta, RegionHub::Surabaya, 1_800)
            .expect("Pesanan demo pertama harus valid"),
        ParcelOrder::new("CXB-9202", RegionHub::Bandung, RegionHub::Makassar, 4_500)
            .expect("Pesanan demo kedua harus valid"),
    ];

    let express_sample = plan_shipment_route(&orders[0], &ExpressRoutePolicy);
    println!(
        "  Rute tunggal (Express): {} | {} | ~{} jam | Rp{}",
        express_sample.tracking_code,
        express_sample.route_summary,
        express_sample.estimated_hours,
        express_sample.total_cost_rupiah
    );

    let same_day_sample = plan_shipment_route(&orders[0], &SameDayRoutePolicy);
    println!(
        "  Rute tunggal (Same-Day): {} | {} | ~{} jam | Rp{}",
        same_day_sample.tracking_code,
        same_day_sample.route_summary,
        same_day_sample.estimated_hours,
        same_day_sample.total_cost_rupiah
    );

    let batch_plans = dispatch_batch_orders(&orders, &StandardRoutePolicy);

    for dispatch_plan in batch_plans {
        println!(
            "  Batch standar: {} | {} | ~{} jam | Rp{}",
            dispatch_plan.tracking_code,
            dispatch_plan.route_summary,
            dispatch_plan.estimated_hours,
            dispatch_plan.total_cost_rupiah
        );
    }
}

/**
 * Menampilkan ringkasan struktur Cargo Workspace dan prinsip kurasi crate eksternal (Kuliah 36).
 */
fn run_workspace_architecture_summary() {
    let workspace_benefits = [
        "Satu Cargo.lock bersama menjaga konsistensi versi dependensi seluruh crate",
        "Satu direktori target/ bersama mempercepat kompilasi antar-modul",
        "Metadata bersama ([workspace.package]) menghindari duplikasi di Cargo.toml",
        "API internal (pub(crate)/pub(super)) tetap tersembunyi di balik facade pub use",
        "Trait RoutePolicy menjaga fungsi inti terbuka untuk ekstensi tanpa modifikasi (OCP & DIP)",
    ];

    for (index, benefit) in workspace_benefits.iter().enumerate() {
        println!("  {}. {benefit}", index + 1);
    }
}

/**
 * Titik masuk utama Modul 7 (Library & Workspaces) yang berperan sebagai thin binary crate
 * pengonsumsi API publik `library_workspaces`.
 */
fn main() {
    println!("=== Latihan 1: Modul, Privasi (pub/pub(crate)/pub(super)) (Kuliah 34) ===");
    run_privacy_and_validation_demo();

    println!("\n=== Latihan 2: Library Crate Facade vs Binary Crate (Kuliah 35) ===");
    run_library_facade_demo();

    println!("\n=== Latihan 3: Cargo Workspaces & Ekosistem crates.io (Kuliah 36) ===");
    run_workspace_architecture_summary();
}
