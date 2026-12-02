//! Probe for the eth_getLogs Filter builder and JSON shape. Prints PROBE lines, never asserts.

use alloy_primitives::{Address, B256};
use alloy_rpc_types_eth::{BlockNumberOrTag, Filter};

fn t(b: u8) -> B256 {
    B256::repeat_byte(b)
}

#[test]
fn r3_probe_filter_json() {
    let a1 = Address::repeat_byte(0xa1);
    let a2 = Address::repeat_byte(0xa2);

    let cases: Vec<(&str, Filter)> = vec![
        ("range_numbers", Filter::new().from_block(1u64).to_block(5u64)),
        ("range_tags", Filter::new().from_block(BlockNumberOrTag::Safe).to_block(BlockNumberOrTag::Latest)),
        ("block_hash", Filter::new().at_block_hash(t(9))),
        ("empty", Filter::new()),
        ("addresses_or", Filter::new().address(vec![a1, a2])),
        ("topic0_only", Filter::new().event_signature(t(1))),
        ("topic1_only", Filter::new().topic1(t(2))),
        ("topic0_or_list", Filter::new().event_signature(vec![t(1), t(2)])),
        ("topic_gap_topic2", Filter::new().event_signature(t(1)).topic2(t(3))),
        ("topic_or_with_gap", Filter::new().topic1(vec![t(4), t(5)]).topic3(t(6))),
        ("topic_or_with_none", Filter::new().topic1(vec![Some(t(4)), None])),
        ("topic_empty_vec", Filter::new().topic1(Vec::<B256>::new())),
    ];

    for (name, f) in cases {
        let json = serde_json::to_string(&f).unwrap();
        println!("PROBE {name} json={json}");
        match serde_json::from_str::<Filter>(&json) {
            Ok(back) => println!("PROBE {name} roundtrip_eq={}", back == f),
            Err(e) => println!("PROBE {name} deserialize_err={e}"),
        }
    }

    // topics array with more than four positions, and a block hash mixed with a range
    let over = r#"{"topics":[null,null,null,null,null]}"#;
    println!("PROBE topics_len5_deser={:?}", serde_json::from_str::<Filter>(over).map(|_| ()).map_err(|e| e.to_string()));
    let mixed = r#"{"blockHash":"0x0909090909090909090909090909090909090909090909090909090909090909","fromBlock":"0x1"}"#;
    println!("PROBE hash_plus_from_deser={:?}", serde_json::from_str::<Filter>(mixed).map(|_| ()).map_err(|e| e.to_string()));
    let hash_null_range = r#"{"blockHash":null,"fromBlock":"0x1","toBlock":"0x5"}"#;
    println!("PROBE nullhash_range_deser={:?}", serde_json::from_str::<Filter>(hash_null_range).map(|f| f.get_from_block()).map_err(|e| e.to_string()));
    let reversed = Filter::new().from_block(9u64).to_block(3u64);
    println!("PROBE reversed_range_valid={:?}", reversed.block_option.ensure_valid_block_range().map_err(|e| e.to_string()));
    let hash_then_range = Filter::new().at_block_hash(t(9)).from_block(3u64);
    println!("PROBE hash_then_from_block_keeps_hash={}", hash_then_range.get_block_hash().is_some());
}
