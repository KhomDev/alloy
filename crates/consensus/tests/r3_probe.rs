//! Probe for the EIP-2718 typed envelope surface. Prints one PROBE line per finding and never
//! asserts, so the CI run reports the full matrix.

use alloy_consensus::{
    transaction::eip4844::TxEip4844Variant, SignableTransaction, TxEip1559, TxEip2930, TxEip4844,
    TxEip4844WithSidecar, TxEip7702, TxEnvelope, TxLegacy,
};
use alloy_eips::{
    eip2718::{Decodable2718, Encodable2718},
    eip2930::AccessList,
    eip4844::BlobTransactionSidecar,
    eip7594::BlobTransactionSidecarVariant,
};
use alloy_primitives::{Address, Signature, TxKind, U256};

fn sig() -> Signature {
    Signature::new(U256::from(0x1234u64), U256::from(0x5678u64), true)
}

fn envelopes() -> Vec<(&'static str, TxEnvelope)> {
    let to = Address::repeat_byte(0x11);
    let legacy = TxLegacy {
        chain_id: Some(1),
        nonce: 1,
        gas_price: 10,
        gas_limit: 21_000,
        to: TxKind::Call(to),
        value: U256::from(1),
        input: Default::default(),
    };
    let eip2930 = TxEip2930 {
        chain_id: 1,
        nonce: 2,
        gas_price: 10,
        gas_limit: 21_000,
        to: TxKind::Call(to),
        value: U256::from(1),
        access_list: AccessList::default(),
        input: Default::default(),
    };
    let eip1559 = TxEip1559 {
        chain_id: 1,
        nonce: 3,
        gas_limit: 21_000,
        max_fee_per_gas: 20,
        max_priority_fee_per_gas: 2,
        to: TxKind::Call(to),
        value: U256::from(1),
        access_list: AccessList::default(),
        input: Default::default(),
    };
    let tx4844 = TxEip4844 {
        chain_id: 1,
        nonce: 4,
        gas_limit: 21_000,
        max_fee_per_gas: 20,
        max_priority_fee_per_gas: 2,
        max_fee_per_blob_gas: 3,
        to,
        value: U256::from(1),
        access_list: AccessList::default(),
        blob_versioned_hashes: vec![Default::default()],
        input: Default::default(),
    };
    let sidecar = TxEip4844WithSidecar {
        tx: tx4844.clone(),
        sidecar: BlobTransactionSidecarVariant::Eip4844(BlobTransactionSidecar {
            blobs: vec![[2; 131072].into()],
            commitments: vec![[3; 48].into()],
            proofs: vec![[4; 48].into()],
        }),
    };
    let eip7702 = TxEip7702 {
        chain_id: 1,
        nonce: 5,
        gas_limit: 21_000,
        max_fee_per_gas: 20,
        max_priority_fee_per_gas: 2,
        to,
        value: U256::from(1),
        access_list: AccessList::default(),
        authorization_list: vec![],
        input: Default::default(),
    };
    vec![
        ("legacy", TxEnvelope::Legacy(legacy.into_signed(sig()))),
        ("eip2930", TxEnvelope::Eip2930(eip2930.into_signed(sig()))),
        ("eip1559", TxEnvelope::Eip1559(eip1559.into_signed(sig()))),
        (
            "eip4844-no-sidecar",
            TxEnvelope::Eip4844(TxEip4844Variant::TxEip4844(tx4844).into_signed(sig())),
        ),
        (
            "eip4844-with-sidecar",
            TxEnvelope::Eip4844(TxEip4844Variant::TxEip4844WithSidecar(sidecar).into_signed(sig())),
        ),
        ("eip7702", TxEnvelope::Eip7702(eip7702.into_signed(sig()))),
    ]
}

#[test]
fn r3_probe_eip2718_matrix() {
    let mut checked = 0usize;
    for (name, env) in envelopes() {
        let enc = env.encoded_2718();
        let mut net = Vec::new();
        env.network_encode(&mut net);
        println!("PROBE {name} consensus_len={} network_len={}", enc.len(), net.len());

        // 1. consensus round trip
        match TxEnvelope::decode_2718_exact(&enc) {
            Ok(dec) => {
                println!("PROBE {name} consensus_roundtrip_eq={}", dec == env);
                println!("PROBE {name} consensus_hash_eq={}", dec.tx_hash() == env.tx_hash());
                println!("PROBE {name} consensus_reencode_eq={}", dec.encoded_2718() == enc);
            }
            Err(e) => println!("PROBE {name} consensus_decode_err={e}"),
        }
        checked += 1;

        // 2. network round trip
        match TxEnvelope::network_decode(&mut net.as_slice()) {
            Ok(dec) => println!("PROBE {name} network_roundtrip_eq={}", dec == env),
            Err(e) => println!("PROBE {name} network_decode_err={e}"),
        }

        // 3. every strict prefix must be rejected by the exact decoder
        let accepted: Vec<usize> =
            (0..enc.len()).filter(|n| TxEnvelope::decode_2718_exact(&enc[..*n]).is_ok()).collect();
        println!("PROBE {name} truncated_consensus_accepted_prefixes={accepted:?}");
        let accepted_net: Vec<usize> = (0..net.len())
            .filter(|n| TxEnvelope::network_decode(&mut &net[..*n]).is_ok())
            .collect();
        println!("PROBE {name} truncated_network_accepted_prefixes={accepted_net:?}");

        // 4. trailing byte after a consensus encoding
        let mut trailing = enc.clone();
        trailing.push(0);
        println!(
            "PROBE {name} trailing_byte_exact_is_err={}",
            TxEnvelope::decode_2718_exact(&trailing).is_err()
        );

        // 5. wrong type byte: swap the typed prefix, or prepend one to a legacy list
        let mut wrong = Vec::new();
        if enc[0] <= 0x7f {
            for ty in 0u8..=0x7f {
                if ty == enc[0] {
                    continue;
                }
                let mut v = enc.clone();
                v[0] = ty;
                if TxEnvelope::decode_2718_exact(&v).is_ok() {
                    wrong.push(ty);
                }
            }
        } else {
            for ty in 0u8..=0x7f {
                let mut v = vec![ty];
                v.extend_from_slice(&enc);
                if TxEnvelope::decode_2718_exact(&v).is_ok() {
                    wrong.push(ty);
                }
            }
        }
        println!("PROBE {name} wrong_type_accepted={wrong:?}");
    }
    println!("PROBE envelopes_checked={checked}");
}
