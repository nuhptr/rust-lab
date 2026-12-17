use crate::domain::{DispatchPlan, ParcelOrder, RegionHub};

/**
 * Tingkat layanan rute pengiriman yang dapat dipilih pelanggan CXB Parcels.
 */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteTier {
    Standard,
    Express,
}

/**
 * Menghitung estimasi durasi transit dalam jam (`pub(crate)`) berdasarkan jarak zona hub,
 * skor prioritas internal paket, dan tingkat layanan rute.
 */
pub(crate) fn estimate_transit_hours(
    origin_hub: RegionHub,
    destination_hub: RegionHub,
    priority_score: u8,
    route_tier: RouteTier,
) -> u16 {
    let zone_distance = u16::from(
        origin_hub
            .zone_index()
            .abs_diff(destination_hub.zone_index()),
    );
    let base_hours = 12 + (zone_distance * 8);
    let priority_reduction = u16::from(priority_score) * 2;
    let adjusted_hours = base_hours.saturating_sub(priority_reduction);

    match route_tier {
        RouteTier::Standard => adjusted_hours.max(6),
        RouteTier::Express => (adjusted_hours / 2).max(4),
    }
}

/**
 * Menghitung total biaya rute dalam rupiah (`pub(crate)`) berdasarkan jarak zona,
 * berat paket, dan tingkat layanan.
 */
pub(crate) fn compute_route_cost(
    origin_hub: RegionHub,
    destination_hub: RegionHub,
    weight_grams: u32,
    route_tier: RouteTier,
) -> u32 {
    let zone_distance = u32::from(
        origin_hub
            .zone_index()
            .abs_diff(destination_hub.zone_index()),
    );
    let billed_kilograms = weight_grams.div_ceil(1_000);
    let base_cost = 10_000 + (zone_distance * 4_000) + (billed_kilograms * 3_500);

    match route_tier {
        RouteTier::Standard => base_cost,
        RouteTier::Express => base_cost + (base_cost / 2),
    }
}

/**
 * Menyusun `DispatchPlan` lengkap untuk sebuah `ParcelOrder` menggunakan helper internal
 * `pub(crate)` di modul `routing` dan metadata internal dari modul `domain`.
 */
pub fn plan_shipment_route(parcel_order: &ParcelOrder, route_tier: RouteTier) -> DispatchPlan {
    let estimated_hours = estimate_transit_hours(
        parcel_order.origin_hub(),
        parcel_order.destination_hub(),
        parcel_order.priority_score(),
        route_tier,
    );

    let total_cost_rupiah = compute_route_cost(
        parcel_order.origin_hub(),
        parcel_order.destination_hub(),
        parcel_order.weight_grams(),
        route_tier,
    );

    let tier_label = match route_tier {
        RouteTier::Standard => "STANDARD",
        RouteTier::Express => "EXPRESS",
    };

    let route_summary = format!(
        "{} -> {} [{}]",
        parcel_order.origin_hub().hub_code(),
        parcel_order.destination_hub().hub_code(),
        tier_label
    );

    DispatchPlan {
        tracking_code: parcel_order.tracking_code().to_string(),
        route_summary,
        estimated_hours,
        total_cost_rupiah,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan rute `Express` selalu lebih cepat dan bertarif lebih tinggi daripada `Standard`.
     */
    #[test]
    fn express_route_is_faster_and_more_expensive_than_standard() {
        let parcel_order =
            ParcelOrder::new("cxb-7001", RegionHub::Jakarta, RegionHub::Surabaya, 2_500)
                .expect("Order valid seharusnya berhasil dibuat");

        let standard_plan = plan_shipment_route(&parcel_order, RouteTier::Standard);
        let express_plan = plan_shipment_route(&parcel_order, RouteTier::Express);

        assert!(express_plan.estimated_hours < standard_plan.estimated_hours);
        assert!(express_plan.total_cost_rupiah > standard_plan.total_cost_rupiah);
        assert_eq!(express_plan.route_summary, "JKT -> SUB [EXPRESS]");
    }
}
