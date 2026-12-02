//! Probe for TransactionBuilder readiness vs build errors. Prints PROBE lines, never asserts.

use alloy_network::{NetworkTransactionBuilder, TransactionBuilder, TransactionBuilder4844, TransactionBuilder7702};
use alloy_primitives::Address;
use alloy_rpc_types_eth::{AccessList, TransactionRequest};

fn base() -> TransactionRequest {
    TransactionRequest::default().with_nonce(0).with_gas_limit(21_000)
}

fn report(name: &str, req: TransactionRequest) {
    let can_build = req.can_build();
    let preferred = req.output_tx_type();
    let checked = req.output_tx_type_checked();
    let complete = req.complete_preferred();
    println!(
        "PROBE {name} can_build={can_build} preferred={preferred:?} checked={checked:?} complete_preferred={complete:?}"
    );
    match req.build_unsigned() {
        Ok(_tx) => println!("PROBE {name} build_unsigned=ok"),
        Err(e) => println!("PROBE {name} build_unsigned_err={}", e.error),
    }
}

#[test]
fn r3_probe_builder_readiness() {
    let to = Address::repeat_byte(0x22);

    report("no_to_gas_price", base().with_gas_price(1));
    report("to_gas_price", base().with_to(to).with_gas_price(1));
    report("create_gas_price", base().into_create().with_gas_price(1));
    report("1559_missing_priority", base().with_to(to).with_max_fee_per_gas(2));
    report(
        "access_list_no_gas_price",
        base().with_to(to).with_access_list(AccessList::default()).with_max_fee_per_gas(2).with_max_priority_fee_per_gas(1),
    );
    report(
        "access_list_and_gas_price",
        base().with_to(to).with_access_list(AccessList::default()).with_gas_price(1),
    );
    report(
        "auth_list_with_gas_price",
        base().with_to(to).with_gas_price(1).with_authorization_list(vec![]),
    );
    report(
        "conflicting_gas_price_and_1559",
        base()
            .with_to(to)
            .with_gas_price(1)
            .with_max_fee_per_gas(2)
            .with_max_priority_fee_per_gas(1),
    );
    report(
        "blob_hashes_no_sidecar",
        base()
            .with_to(to)
            .with_max_fee_per_gas(2)
            .with_max_priority_fee_per_gas(1)
            .with_max_fee_per_blob_gas(3)
            .with_blob_versioned_hashes(vec![Default::default()]),
    );
    report(
        "max_fee_per_blob_only",
        base().with_to(to).with_max_fee_per_gas(2).with_max_priority_fee_per_gas(1).with_max_fee_per_blob_gas(3),
    );
}
