mod domain;
mod routing;

pub use domain::{DispatchPlan, ParcelOrder, RegionHub};
pub use routing::{
    ExpressRoutePolicy, RoutePolicy, RouteTier, SameDayRoutePolicy, StandardRoutePolicy,
    plan_shipment_route,
};

/**
 * Memproses sekumpulan pesanan pengiriman sekaligus melalui API publik library
 * dengan menyuntikkan abstraksi `RoutePolicy` (DIP) dan mengembalikan seluruh
 * rencana pengiriman (`DispatchPlan`) yang dihasilkan.
 */
pub fn dispatch_batch_orders(
    parcel_orders: &[ParcelOrder],
    route_policy: &dyn RoutePolicy,
) -> Vec<DispatchPlan> {
    parcel_orders
        .iter()
        .map(|parcel_order| plan_shipment_route(parcel_order, route_policy))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Kebijakan rute mock bertarif datar untuk memverifikasi penyuntikan dependensi (DIP)
     * dan keterbukaan ekstensi (OCP) melalui facade publik `dispatch_batch_orders`.
     */
    struct FlatRateMockPolicy;

    impl RoutePolicy for FlatRateMockPolicy {
        /**
         * Mengembalikan label layanan tiruan (`"MOCK_FLAT"`).
         */
        fn tier_label(&self) -> &'static str {
            "MOCK_FLAT"
        }

        /**
         * Mengembalikan estimasi durasi transit tetap 5 jam.
         */
        fn estimate_transit_hours(
            &self,
            _origin_hub: RegionHub,
            _destination_hub: RegionHub,
            _priority_score: u8,
        ) -> u16 {
            5
        }

        /**
         * Mengembalikan biaya tetap Rp20.000 untuk seluruh pengiriman uji.
         */
        fn compute_route_cost(
            &self,
            _origin_hub: RegionHub,
            _destination_hub: RegionHub,
            _weight_grams: u32,
        ) -> u32 {
            20_000
        }
    }

    /**
     * Memastikan facade publik `library_workspaces` dapat membangun pesanan valid
     * dan menghasilkan rencana batch secara konsisten menggunakan `StandardRoutePolicy`.
     */
    #[test]
    fn dispatches_batch_orders_through_public_facade() {
        let first_order = ParcelOrder::new("CXB-8001", RegionHub::Jakarta, RegionHub::Bandung, 900)
            .expect("Order pertama valid");
        let second_order =
            ParcelOrder::new("CXB-8002", RegionHub::Surabaya, RegionHub::Makassar, 4_200)
                .expect("Order kedua valid");

        let dispatch_plans =
            dispatch_batch_orders(&[first_order, second_order], &StandardRoutePolicy);

        assert_eq!(dispatch_plans.len(), 2);
        assert_eq!(dispatch_plans[0].tracking_code, "CXB-8001");
        assert_eq!(dispatch_plans[0].route_summary, "JKT -> BDG [STANDARD]");
        assert_eq!(dispatch_plans[1].route_summary, "SUB -> UPG [STANDARD]");
    }

    /**
     * Memastikan `dispatch_batch_orders` menerima kebijakan `SameDayRoutePolicy` maupun
     * kebijakan mock kustom tanpa memodifikasi kode inti library (OCP & DIP).
     */
    #[test]
    fn dispatches_batch_orders_with_extensible_route_policies() {
        let parcel_orders = [
            ParcelOrder::new("CXB-8101", RegionHub::Jakarta, RegionHub::Surabaya, 1_500)
                .expect("Order same-day valid"),
            ParcelOrder::new("CXB-8102", RegionHub::Bandung, RegionHub::Jakarta, 800)
                .expect("Order kedua valid"),
        ];

        let same_day_plans = dispatch_batch_orders(&parcel_orders, &SameDayRoutePolicy);
        let mock_plans = dispatch_batch_orders(&parcel_orders, &FlatRateMockPolicy);

        assert_eq!(same_day_plans[0].route_summary, "JKT -> SUB [SAME_DAY]");
        assert_eq!(mock_plans[0].route_summary, "JKT -> SUB [MOCK_FLAT]");
        assert_eq!(mock_plans[0].estimated_hours, 5);
        assert_eq!(mock_plans[0].total_cost_rupiah, 20_000);
        assert_eq!(mock_plans[1].route_summary, "BDG -> JKT [MOCK_FLAT]");
    }

    /**
     * Memastikan konstruktor `ParcelOrder::new` menolak resi tidak valid dan berat nol.
     */
    #[test]
    fn rejects_invalid_parcel_orders() {
        let invalid_code_result =
            ParcelOrder::new("INV-123", RegionHub::Jakarta, RegionHub::Bandung, 1_000);
        let zero_weight_result =
            ParcelOrder::new("CXB-9001", RegionHub::Jakarta, RegionHub::Bandung, 0);

        assert!(invalid_code_result.is_err());
        assert!(zero_weight_result.is_err());
    }
}
