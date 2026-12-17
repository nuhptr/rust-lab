use crate::domain::{DispatchPlan, ParcelOrder, RegionHub};

/**
 * Kontrak kebijakan rute pengiriman CXB Parcels (OCP & DIP).
 * Memungkinkan penambahan tingkat layanan atau kebijakan tarif baru tanpa
 * mengubah logika inti `plan_shipment_route` maupun `dispatch_batch_orders`.
 */
pub trait RoutePolicy {
    /**
     * Mengembalikan label tingkat layanan untuk ringkasan rute pada manifes pengiriman.
     */
    fn tier_label(&self) -> &'static str;

    /**
     * Menghitung estimasi durasi transit dalam jam berdasarkan hub asal,
     * hub tujuan, dan skor prioritas internal paket.
     */
    fn estimate_transit_hours(
        &self,
        origin_hub: RegionHub,
        destination_hub: RegionHub,
        priority_score: u8,
    ) -> u16;

    /**
     * Menghitung total biaya pengiriman dalam rupiah berdasarkan hub asal,
     * hub tujuan, dan berat paket dalam gram.
     */
    fn compute_route_cost(
        &self,
        origin_hub: RegionHub,
        destination_hub: RegionHub,
        weight_grams: u32,
    ) -> u32;
}

/**
 * Menghitung durasi transit dasar (`pub(crate)`) sebelum penyesuaian tingkat layanan
 * berdasarkan jarak zona geografis hub dan reduksi skor prioritas internal.
 */
pub(crate) fn calculate_adjusted_base_hours(
    origin_hub: RegionHub,
    destination_hub: RegionHub,
    priority_score: u8,
) -> u16 {
    let zone_distance = u16::from(
        origin_hub
            .zone_index()
            .abs_diff(destination_hub.zone_index()),
    );
    let base_hours = 12 + (zone_distance * 8);
    let priority_reduction = u16::from(priority_score) * 2;

    base_hours.saturating_sub(priority_reduction)
}

/**
 * Menghitung biaya dasar rute dalam rupiah (`pub(crate)`) berdasarkan jarak zona
 * antar-hub dan berat tertagih yang dibulatkan ke atas per kilogram.
 */
pub(crate) fn calculate_base_route_cost(
    origin_hub: RegionHub,
    destination_hub: RegionHub,
    weight_grams: u32,
) -> u32 {
    let zone_distance = u32::from(
        origin_hub
            .zone_index()
            .abs_diff(destination_hub.zone_index()),
    );
    let billed_kilograms = weight_grams.div_ceil(1_000);

    10_000 + (zone_distance * 4_000) + (billed_kilograms * 3_500)
}

/**
 * Kebijakan rute reguler dengan tarif ekonomis dan durasi transit standar.
 */
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StandardRoutePolicy;

impl RoutePolicy for StandardRoutePolicy {
    /**
     * Mengembalikan label layanan standar (`"STANDARD"`).
     */
    fn tier_label(&self) -> &'static str {
        "STANDARD"
    }

    /**
     * Menghitung estimasi durasi transit layanan standar dengan batas minimum 6 jam.
     */
    fn estimate_transit_hours(
        &self,
        origin_hub: RegionHub,
        destination_hub: RegionHub,
        priority_score: u8,
    ) -> u16 {
        let adjusted_hours =
            calculate_adjusted_base_hours(origin_hub, destination_hub, priority_score);

        adjusted_hours.max(6)
    }

    /**
     * Menghitung biaya layanan standar sesuai tarif dasar tanpa biaya tambahan.
     */
    fn compute_route_cost(
        &self,
        origin_hub: RegionHub,
        destination_hub: RegionHub,
        weight_grams: u32,
    ) -> u32 {
        calculate_base_route_cost(origin_hub, destination_hub, weight_grams)
    }
}

/**
 * Kebijakan rute kilat dengan pemangkasan waktu transit 50% dan tambahan biaya 50%.
 */
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExpressRoutePolicy;

impl RoutePolicy for ExpressRoutePolicy {
    /**
     * Mengembalikan label layanan kilat (`"EXPRESS"`).
     */
    fn tier_label(&self) -> &'static str {
        "EXPRESS"
    }

    /**
     * Menghitung estimasi durasi transit layanan kilat dengan batas minimum 4 jam.
     */
    fn estimate_transit_hours(
        &self,
        origin_hub: RegionHub,
        destination_hub: RegionHub,
        priority_score: u8,
    ) -> u16 {
        let adjusted_hours =
            calculate_adjusted_base_hours(origin_hub, destination_hub, priority_score);

        (adjusted_hours / 2).max(4)
    }

    /**
     * Menghitung biaya layanan kilat sebesar 150% dari tarif dasar rute.
     */
    fn compute_route_cost(
        &self,
        origin_hub: RegionHub,
        destination_hub: RegionHub,
        weight_grams: u32,
    ) -> u32 {
        let base_cost = calculate_base_route_cost(origin_hub, destination_hub, weight_grams);

        base_cost + (base_cost / 2)
    }
}

/**
 * Kebijakan rute pengiriman di hari yang sama (Same-Day) sebagai ekstensi OCP
 * yang ditambahkan tanpa memodifikasi fungsi perencana rute yang sudah ada.
 */
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SameDayRoutePolicy;

impl RoutePolicy for SameDayRoutePolicy {
    /**
     * Mengembalikan label layanan same-day (`"SAME_DAY"`).
     */
    fn tier_label(&self) -> &'static str {
        "SAME_DAY"
    }

    /**
     * Menghitung estimasi durasi transit layanan same-day dengan batas minimum 2 jam.
     */
    fn estimate_transit_hours(
        &self,
        origin_hub: RegionHub,
        destination_hub: RegionHub,
        priority_score: u8,
    ) -> u16 {
        let adjusted_hours =
            calculate_adjusted_base_hours(origin_hub, destination_hub, priority_score);

        (adjusted_hours / 4).max(2)
    }

    /**
     * Menghitung biaya layanan same-day sebesar dua kali lipat dari tarif dasar rute.
     */
    fn compute_route_cost(
        &self,
        origin_hub: RegionHub,
        destination_hub: RegionHub,
        weight_grams: u32,
    ) -> u32 {
        let base_cost = calculate_base_route_cost(origin_hub, destination_hub, weight_grams);

        base_cost * 2
    }
}

/**
 * Enum pilihan tingkat layanan bawaan CXB Parcels yang juga mengimplementasikan
 * `RoutePolicy` agar pemanggil dapat memilih layanan secara dinamis lewat konfigurasi.
 */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteTier {
    Standard,
    Express,
    SameDay,
}

impl RoutePolicy for RouteTier {
    /**
     * Mendelegasikan label tingkat layanan ke implementasi kebijakan rute yang sesuai.
     */
    fn tier_label(&self) -> &'static str {
        match self {
            Self::Standard => StandardRoutePolicy.tier_label(),
            Self::Express => ExpressRoutePolicy.tier_label(),
            Self::SameDay => SameDayRoutePolicy.tier_label(),
        }
    }

    /**
     * Mendelegasikan perhitungan estimasi waktu transit ke kebijakan rute yang sesuai.
     */
    fn estimate_transit_hours(
        &self,
        origin_hub: RegionHub,
        destination_hub: RegionHub,
        priority_score: u8,
    ) -> u16 {
        match self {
            Self::Standard => StandardRoutePolicy.estimate_transit_hours(
                origin_hub,
                destination_hub,
                priority_score,
            ),
            Self::Express => ExpressRoutePolicy.estimate_transit_hours(
                origin_hub,
                destination_hub,
                priority_score,
            ),
            Self::SameDay => SameDayRoutePolicy.estimate_transit_hours(
                origin_hub,
                destination_hub,
                priority_score,
            ),
        }
    }

    /**
     * Mendelegasikan perhitungan biaya pengiriman ke kebijakan rute yang sesuai.
     */
    fn compute_route_cost(
        &self,
        origin_hub: RegionHub,
        destination_hub: RegionHub,
        weight_grams: u32,
    ) -> u32 {
        match self {
            Self::Standard => {
                StandardRoutePolicy.compute_route_cost(origin_hub, destination_hub, weight_grams)
            }
            Self::Express => {
                ExpressRoutePolicy.compute_route_cost(origin_hub, destination_hub, weight_grams)
            }
            Self::SameDay => {
                SameDayRoutePolicy.compute_route_cost(origin_hub, destination_hub, weight_grams)
            }
        }
    }
}

/**
 * Menyusun `DispatchPlan` lengkap untuk sebuah `ParcelOrder` dengan bergantung pada
 * abstraksi trait `RoutePolicy` (DIP & OCP) serta metadata internal dari modul `domain`.
 */
pub fn plan_shipment_route(
    parcel_order: &ParcelOrder,
    route_policy: &dyn RoutePolicy,
) -> DispatchPlan {
    let estimated_hours = route_policy.estimate_transit_hours(
        parcel_order.origin_hub(),
        parcel_order.destination_hub(),
        parcel_order.priority_score(),
    );

    let total_cost_rupiah = route_policy.compute_route_cost(
        parcel_order.origin_hub(),
        parcel_order.destination_hub(),
        parcel_order.weight_grams(),
    );

    let route_summary = format!(
        "{} -> {} [{}]",
        parcel_order.origin_hub().hub_code(),
        parcel_order.destination_hub().hub_code(),
        route_policy.tier_label()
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
     * Kebijakan rute tiruan khusus pengujian untuk membuktikan OCP dan DIP:
     * perilaku baru dapat disuntikkan ke `plan_shipment_route` tanpa mengubah kode library.
     */
    struct PartnerPromoRoutePolicy;

    impl RoutePolicy for PartnerPromoRoutePolicy {
        /**
         * Mengembalikan label khusus promo mitra (`"PARTNER_PROMO"`).
         */
        fn tier_label(&self) -> &'static str {
            "PARTNER_PROMO"
        }

        /**
         * Mengembalikan estimasi waktu transit tetap 18 jam untuk seluruh rute promo.
         */
        fn estimate_transit_hours(
            &self,
            _origin_hub: RegionHub,
            _destination_hub: RegionHub,
            _priority_score: u8,
        ) -> u16 {
            18
        }

        /**
         * Mengembalikan tarif datar promo Rp15.000 terlepas dari jarak dan berat paket.
         */
        fn compute_route_cost(
            &self,
            _origin_hub: RegionHub,
            _destination_hub: RegionHub,
            _weight_grams: u32,
        ) -> u32 {
            15_000
        }
    }

    /**
     * Memastikan urutan kecepatan dan tarif antar kebijakan bawaan konsisten:
     * `SameDayRoutePolicy` lebih cepat dan mahal dari `ExpressRoutePolicy`,
     * dan `ExpressRoutePolicy` lebih cepat dan mahal dari `StandardRoutePolicy`.
     */
    #[test]
    fn built_in_policies_scale_transit_speed_and_cost_consistently() {
        let parcel_order =
            ParcelOrder::new("cxb-7001", RegionHub::Jakarta, RegionHub::Surabaya, 2_500)
                .expect("Order valid seharusnya berhasil dibuat");

        let standard_plan = plan_shipment_route(&parcel_order, &StandardRoutePolicy);
        let express_plan = plan_shipment_route(&parcel_order, &ExpressRoutePolicy);
        let same_day_plan = plan_shipment_route(&parcel_order, &SameDayRoutePolicy);

        assert!(same_day_plan.estimated_hours < express_plan.estimated_hours);
        assert!(express_plan.estimated_hours < standard_plan.estimated_hours);
        assert!(same_day_plan.total_cost_rupiah > express_plan.total_cost_rupiah);
        assert!(express_plan.total_cost_rupiah > standard_plan.total_cost_rupiah);
        assert_eq!(express_plan.route_summary, "JKT -> SUB [EXPRESS]");
        assert_eq!(same_day_plan.route_summary, "JKT -> SUB [SAME_DAY]");
    }

    /**
     * Memastikan `RouteTier` sebagai enum yang mengimplementasikan `RoutePolicy`
     * menghasilkan rencana pengiriman yang identik dengan struct kebijakan masing-masing.
     */
    #[test]
    fn route_tier_enum_delegates_consistently_to_policy_structs() {
        let parcel_order =
            ParcelOrder::new("CXB-7002", RegionHub::Bandung, RegionHub::Makassar, 1_500)
                .expect("Order valid seharusnya berhasil dibuat");

        let struct_plan = plan_shipment_route(&parcel_order, &SameDayRoutePolicy);
        let enum_plan = plan_shipment_route(&parcel_order, &RouteTier::SameDay);

        assert_eq!(struct_plan, enum_plan);
    }

    /**
     * Memastikan kebijakan kustom eksternal (`PartnerPromoRoutePolicy`) dapat langsung
     * digunakan oleh `plan_shipment_route` melalui trait `RoutePolicy` (OCP & DIP).
     */
    #[test]
    fn supports_custom_route_policy_without_modifying_planner() {
        let parcel_order =
            ParcelOrder::new("CXB-7003", RegionHub::Jakarta, RegionHub::Makassar, 3_000)
                .expect("Order valid seharusnya berhasil dibuat");

        let custom_plan = plan_shipment_route(&parcel_order, &PartnerPromoRoutePolicy);

        assert_eq!(custom_plan.tracking_code, "CXB-7003");
        assert_eq!(custom_plan.route_summary, "JKT -> UPG [PARTNER_PROMO]");
        assert_eq!(custom_plan.estimated_hours, 18);
        assert_eq!(custom_plan.total_cost_rupiah, 15_000);
    }
}
