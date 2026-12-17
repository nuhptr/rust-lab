mod domain;
mod routing;

pub use domain::{DispatchPlan, ParcelOrder, RegionHub};
pub use routing::{RouteTier, plan_shipment_route};

/**
 * Memproses sekumpulan pesanan pengiriman sekaligus melalui API publik library
 * dan mengembalikan seluruh rencana pengiriman (`DispatchPlan`) yang dihasilkan.
 */
pub fn dispatch_batch_orders(
    parcel_orders: &[ParcelOrder],
    route_tier: RouteTier,
) -> Vec<DispatchPlan> {
    parcel_orders
        .iter()
        .map(|parcel_order| plan_shipment_route(parcel_order, route_tier))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan facade publik `library_workspaces` dapat membangun pesanan valid
     * dan menghasilkan rencana batch secara konsisten.
     */
    #[test]
    fn dispatches_batch_orders_through_public_facade() {
        let first_order = ParcelOrder::new("CXB-8001", RegionHub::Jakarta, RegionHub::Bandung, 900)
            .expect("Order pertama valid");
        let second_order =
            ParcelOrder::new("CXB-8002", RegionHub::Surabaya, RegionHub::Makassar, 4_200)
                .expect("Order kedua valid");

        let plans = dispatch_batch_orders(&[first_order, second_order], RouteTier::Standard);

        assert_eq!(plans.len(), 2);
        assert_eq!(plans[0].tracking_code, "CXB-8001");
        assert_eq!(plans[0].route_summary, "JKT -> BDG [STANDARD]");
        assert_eq!(plans[1].route_summary, "SUB -> UPG [STANDARD]");
    }

    /**
     * Memastikan konstruktor `ParcelOrder::new` menolak resi tidak valid dan berat nol.
     */
    #[test]
    fn rejects_invalid_parcel_orders() {
        let bad_code = ParcelOrder::new("INV-123", RegionHub::Jakarta, RegionHub::Bandung, 1_000);
        let zero_weight = ParcelOrder::new("CXB-9001", RegionHub::Jakarta, RegionHub::Bandung, 0);

        assert!(bad_code.is_err());
        assert!(zero_weight.is_err());
    }
}
