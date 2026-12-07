use laravel::db::{Json, seeder};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::models::{
    BankPickup, BankPickupStatus, DsrReconcilingItem, DsrReport, ShiftCollection, ShiftDeposit, User, VdsEntry,
};

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().unwrap_or_default()
}

fn day(value: &str) -> laravel::Result<Date> {
    Ok(value.parse::<Date>()?)
}

#[seeder(without_events)]
pub async fn operations() -> laravel::Result<()> {
    if ShiftDeposit::query().exists().await? {
        return Ok(());
    }

    let admin = User::first_where(User::email.eq("admin@trace.local")).await?;
    let user_id = admin.as_ref().map(|u| u.id);

    let deposit_rows = [
        (
            "VLX-AG1",
            "2026-12-01",
            "1ST SHIFT",
            "SLIP-0001",
            "Cash Sale",
            "48500.00",
            "Cash",
            "BDO",
            "00123-4567-89",
        ),
        (
            "VLX-AG1",
            "2026-12-02",
            "2ND SHIFT",
            "SLIP-0002",
            "Prepayment",
            "24250.00",
            "Cash",
            "BDO",
            "00123-4567-89",
        ),
        (
            "VLX-AG2",
            "2026-12-03",
            "1ST SHIFT",
            "SLIP-0003",
            "Credit Payment",
            "36800.00",
            "Cheque",
            "BPI",
            "00456-7890-12",
        ),
        (
            "VLX-AG1",
            "2026-12-04",
            "1ST SHIFT",
            "SLIP-0004",
            "Cash Sale",
            "52100.00",
            "Cash",
            "BDO",
            "00123-4567-89",
        ),
        (
            "VLX-AG2",
            "2026-12-05",
            "2ND SHIFT",
            "SLIP-0005",
            "Cash Sale",
            "41900.00",
            "Cash",
            "Metrobank",
            "00987-6543-21",
        ),
    ];

    for (station_id, d, shift, slip, source, amt, dtype, bank, acct) in deposit_rows {
        create!(ShiftDeposit {
            user_id,
            station_id,
            date: day(d)?,
            shift,
            deposit_slip_ref: slip,
            source,
            amount: dec(amt),
            deposit_type: dtype,
            bank_name: bank,
            bank_account_no: acct,
            created_by: "System Seeder",
        })
        .await?;
    }

    let collection_rows = [
        (
            "2026-12-01",
            "VLX-AG1",
            "1ST SHIFT",
            "AR TRADE - LGU/BIDDING : LGU CDO (2026)",
            "Credit Payment",
            "COL-SLIP-0001",
            "SOA-1021",
            "Check",
            "CR-4401",
            "28500.00",
            "",
            "CHK-88912",
            "2026-12-01",
            "BPI",
            "Q4 Fleet Settlement",
        ),
        (
            "2026-12-02",
            "VLX-AG1",
            "2ND SHIFT",
            "AR TRADE - NON RELATED : FAST DISTRIBUTION CORPORATION",
            "Prepayment",
            "COL-SLIP-0002",
            "SOA-1022",
            "Paymaya",
            "CR-4402",
            "15400.00",
            "MAYA-778210",
            "",
            "",
            "",
            "Prepaid diesel allocation",
        ),
        (
            "2026-12-03",
            "VLX-AG2",
            "1ST SHIFT",
            "AR TRADE - DEALERSHIP : LABITAD FUEL RETAILING (VELOX IPONAN DEALERSHIP)",
            "Credit Payment",
            "COL-SLIP-0003",
            "SOA-1023",
            "Cash",
            "CR-4403",
            "32100.00",
            "",
            "",
            "",
            "",
            "Settled at station counter",
        ),
        (
            "2026-12-04",
            "VLX-AG2",
            "2ND SHIFT",
            "AR TRADE - NON RELATED : PETRON CORPORATION",
            "Rental Payment",
            "COL-SLIP-0004",
            "SOA-1024",
            "Gcash",
            "CR-4404",
            "12750.00",
            "",
            "",
            "",
            "",
            "Monthly bay rental",
        ),
        (
            "2026-12-05",
            "VLX-AG1",
            "1ST SHIFT",
            "AR TRADE - LGU/BIDDING : DPWH 1ST DISTRICT CDOC",
            "Credit Payment",
            "COL-SLIP-0005",
            "SOA-1025",
            "Credit Card",
            "CR-4405",
            "22300.00",
            "",
            "",
            "",
            "",
            "POS settlement",
        ),
    ];

    for (d, st, sh, cust, purp, slip, soa, ptype, cr, amt, maya, chk, chk_dt, bank, rem) in collection_rows {
        create!(ShiftCollection {
            user_id,
            date: day(d)?,
            station_id: st,
            shift: sh,
            customer: cust,
            purpose: purp,
            deposit_slip_ref: slip,
            soa_ref: soa,
            payment_type: ptype,
            cr_ar_no: cr,
            amount: dec(amt),
            maya_payment_ref: maya,
            check_no: chk,
            check_date: chk_dt,
            issuing_bank: bank,
            remarks: Some(rem.to_owned()),
            created_by: "System Seeder",
        })
        .await?;
    }

    let pickup_rows = [
        (
            "VLX-AG1",
            "2026-12-01",
            "14:15",
            "Armored Guard J. Reyes",
            "BPK-SLIP-0001",
            "Cash",
            "48500.00",
            "48500.00",
            BankPickupStatus::Deposited,
        ),
        (
            "VLX-AG2",
            "2026-12-03",
            "15:00",
            "Armored Guard M. Santos",
            "BPK-SLIP-0002",
            "Cheque",
            "36800.00",
            "36800.00",
            BankPickupStatus::Deposited,
        ),
        (
            "VLX-AG1",
            "2026-12-05",
            "16:20",
            "Armored Guard R. Cruz",
            "BPK-SLIP-0003",
            "Cash",
            "52100.00",
            "52100.00",
            BankPickupStatus::InTransit,
        ),
    ];

    for (st, pd, pt, rep, slip, dtype, samt, camt, status) in pickup_rows {
        create!(BankPickup {
            user_id,
            station_id: st,
            pick_up_date: day(pd)?,
            pick_up_time: pt,
            bank_representative: rep,
            deposit_slip_ref: slip,
            deposit_type: dtype,
            slip_amount: dec(samt),
            counted_amount: dec(camt),
            status,
            created_by: "System Seeder",
        })
        .await?;
    }

    let vds_rows = [
        (
            "VLX-AG1",
            "2026-12-01",
            "VDS-SLIP-0001",
            "VDS-0001",
            "2026-12-02",
            "09:30",
            "Cash",
            "48500.00",
        ),
        (
            "VLX-AG1",
            "2026-12-02",
            "VDS-SLIP-0002",
            "VDS-0002",
            "2026-12-03",
            "10:15",
            "Cash",
            "24250.00",
        ),
        (
            "VLX-AG2",
            "2026-12-03",
            "VDS-SLIP-0003",
            "VDS-0003",
            "2026-12-04",
            "11:05",
            "Cheque",
            "36800.00",
        ),
    ];

    for (st, d, slip, vds, dd, dt, dtype, amt) in vds_rows {
        create!(VdsEntry {
            user_id,
            station_id: st,
            date: day(d)?,
            deposit_slip_ref: slip,
            vds_ref_no: vds,
            deposit_date: day(dd)?,
            deposit_time: dt,
            deposit_type: dtype,
            amount: dec(amt),
            created_by: "System Seeder",
        })
        .await?;
    }

    let dsr_rows = [
        (
            "VLX-AG1",
            "Mindanao : Region X : MisOr : CDO : Agusan 1",
            "2026-12-01",
            "1ST SHIFT",
            "48500.00",
            "48500.00",
            "0.00",
            "2026-12-02",
            "48500.00",
            "1200.00",
            "4500.00",
            "3800.00",
            "2600.00",
            vec![],
        ),
        (
            "VLX-AG1",
            "Mindanao : Region X : MisOr : CDO : Agusan 1",
            "2026-12-04",
            "1ST SHIFT",
            "52350.00",
            "52100.00",
            "-250.00",
            "2026-12-05",
            "52100.00",
            "1800.00",
            "6200.00",
            "5100.00",
            "3400.00",
            vec![DsrReconcilingItem {
                item: "CHARGE TO PUMP CALIBRATION TEST".to_owned(),
                amount: dec("250.00"),
            }],
        ),
        (
            "VLX-AG2",
            "Mindanao : Region X : MisOr : CDO : Agusan 2",
            "2026-12-05",
            "2ND SHIFT",
            "41900.00",
            "41900.00",
            "0.00",
            "",
            "0.00",
            "950.00",
            "3100.00",
            "4250.00",
            "2150.00",
            vec![],
        ),
    ];

    for (st, st_name, d, sh, cta, coh, var, dd, cd, deb, cred, gc, pm, items) in dsr_rows {
        create!(DsrReport {
            user_id,
            station_id: st,
            station: st_name,
            date: day(d)?,
            shift: sh,
            cash_to_be_accounted: dec(cta),
            cash_on_hand: dec(coh),
            variance: dec(var),
            date_deposited: dd,
            cash_deposited: dec(cd),
            debit: dec(deb),
            credit: dec(cred),
            gcash: dec(gc),
            paymaya: dec(pm),
            reconciling_items: Json(items),
            created_by: "System Seeder",
        })
        .await?;
    }

    Ok(())
}
