/**
 * Menerapkan aturan kalkulasi tarif berbasis trait `Fn` (meminjam lingkungan secara immutable)
 * sehingga closure dapat dipanggil berulang kali tanpa mengubah status eksternal.
 */
pub fn apply_pricing_rule<PricingRule>(base_fee_rupiah: u32, pricing_rule: PricingRule) -> u32
where
    PricingRule: Fn(u32) -> u32,
{
    pricing_rule(base_fee_rupiah)
}

/**
 * Menerapkan aturan diskon ke sekelompok paket menggunakan trait `FnMut`
 * agar closure dapat memutasi kuota voucher atau statistik internal selama pemrosesan batch.
 */
pub fn apply_batch_discounts<DiscountRule>(
    parcel_fees: &[u32],
    mut discount_rule: DiscountRule,
) -> Vec<u32>
where
    DiscountRule: FnMut(u32) -> u32,
{
    let mut final_fees = Vec::with_capacity(parcel_fees.len());

    for &fee_rupiah in parcel_fees {
        final_fees.push(discount_rule(fee_rupiah));
    }

    final_fees
}

/**
 * Menyelesaikan penukaran voucher sekali pakai menggunakan trait `FnOnce`
 * karena closure mengonsumsi nilai owned (*move*) seperti stempel operator.
 */
pub fn finalize_voucher_redemption<RedeemAction>(
    voucher_code: String,
    redeem_action: RedeemAction,
) -> String
where
    RedeemAction: FnOnce(String) -> String,
{
    redeem_action(voucher_code)
}

/**
 * Menjalankan demonstrasi Kuliah 31 tentang perbedaan closure `Fn`, `FnMut`, dan `FnOnce`
 * pada perhitungan tarif dan diskon pengiriman CXB Parcels.
 */
pub fn run() {
    let service_tax_percent = 10;
    let add_service_tax = |base_fee: u32| base_fee + (base_fee * service_tax_percent / 100);
    let taxed_fee = apply_pricing_rule(30_000, add_service_tax);
    println!("  [Fn] Tarif Rp30000 + pajak {service_tax_percent}% = Rp{taxed_fee}");

    let parcel_fees = [25_000, 40_000, 18_000];
    let mut remaining_vouchers: u32 = 2;
    let discount_amount: u32 = 5_000;

    let discounted_fees = apply_batch_discounts(&parcel_fees, |fee_rupiah| {
        if remaining_vouchers > 0 {
            remaining_vouchers -= 1;

            fee_rupiah.saturating_sub(discount_amount)
        } else {
            fee_rupiah
        }
    });

    println!(
        "  [FnMut] Tarif setelah kuota diskon: {:?} (sisa voucher: {remaining_vouchers})",
        discounted_fees
    );

    let operator_stamp = String::from("DISAHKAN-KASIR-JKT01");
    let receipt_note =
        finalize_voucher_redemption(String::from("CXB-PROMO-2026"), move |voucher_code| {
            format!("Voucher {voucher_code} dipakai [{operator_stamp}]")
        });

    println!("  [FnOnce] {receipt_note}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * Memastikan closure `Fn` dapat digunakan berkali-kali dengan menangkap tarif pajak immutable.
     */
    #[test]
    fn applies_immutable_fn_pricing_rule() {
        let insurance_fee = 2_500;
        let pricing_rule = |base_fee: u32| base_fee + insurance_fee;

        assert_eq!(apply_pricing_rule(20_000, pricing_rule), 22_500);
        assert_eq!(apply_pricing_rule(35_000, pricing_rule), 37_500);
    }

    /**
     * Memastikan closure `FnMut` memutasi kuota diskon dengan benar hingga habis.
     */
    #[test]
    fn applies_stateful_fn_mut_batch_discount() {
        let parcel_fees = [20_000, 15_000, 30_000];
        let mut remaining_quota = 2;

        let result_fees = apply_batch_discounts(&parcel_fees, |fee_rupiah| {
            if remaining_quota > 0 {
                remaining_quota -= 1;

                fee_rupiah.saturating_sub(5_000)
            } else {
                fee_rupiah
            }
        });

        assert_eq!(result_fees, vec![15_000, 10_000, 30_000]);
        assert_eq!(remaining_quota, 0);
    }

    /**
     * Memastikan closure `FnOnce` mengonsumsi data owned untuk menghasilkan bukti penukaran.
     */
    #[test]
    fn consumes_owned_stamp_in_fn_once_redemption() {
        let operator_stamp = String::from("OP-09");
        let receipt = finalize_voucher_redemption(String::from("HEMAT5K"), move |voucher_code| {
            format!("{voucher_code}:{operator_stamp}")
        });

        assert_eq!(receipt, "HEMAT5K:OP-09");
    }
}
