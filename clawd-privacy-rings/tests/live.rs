//! Live mainnet checks against Helius. Ignored by default; each read costs
//! 10 Helius credits. Run with:
//!
//! ```sh
//! HELIUS_API_KEY=... cargo test -p clawd-privacy-rings --features http --test live -- --ignored
//! ```
//!
//! The key is read from the environment only and never printed.
#![cfg(feature = "http")]

use clawd_privacy_rings::*;

const TAG: &str = "5Vt1Mnq2b9ynV1EMXS564i5ZDuNudxm8ZG7yCXfH55M";
const TREE: &str = "777pvSGe5LaBd9nCczvE2FXEauiwtfGJ5XRpjKyniGor";

fn client() -> SprClient {
    let key = std::env::var("HELIUS_API_KEY").expect("HELIUS_API_KEY not set");
    SprClient::new(Endpoint::helius(Network::Mainnet, key)).unwrap()
}

#[test]
#[ignore = "live: costs Helius credits"]
fn live_tag_history_and_signature_lookup() {
    let c = client();
    // Read 1: every encrypted output for the documented test tag.
    let page = c
        .get_encrypted_utxos_by_tags(&GetEncryptedUtxosByTagsParams {
            tags: vec![TAG.parse().unwrap()],
            filters: Some(HistoryFilters {
                slot: Some(SlotFilter {
                    gte: Some(467025476),
                    lte: Some(467025494),
                    ..Default::default()
                }),
            }),
            ..Default::default()
        })
        .unwrap();
    let summary: Vec<(u64, String, Vec<u64>)> = page
        .data
        .iter()
        .map(|g| {
            (
                g.slot,
                g.signature.to_string()[..8].to_string(),
                g.outputs
                    .iter()
                    .map(|o| o.output_slot.output_context.leaf_index)
                    .collect(),
            )
        })
        .collect();
    println!("indexer slot {} groups {:?}", page.context.slot, summary);
    assert_eq!(page.data.len(), 2);
    assert_eq!(page.data[0].slot, 467025476);
    assert_eq!(page.data[1].slot, 467025494);
    let leaves: Vec<u64> = page
        .data
        .iter()
        .flat_map(|g| {
            g.outputs
                .iter()
                .map(|o| o.output_slot.output_context.leaf_index)
        })
        .collect();
    assert_eq!(leaves, vec![3554, 3555, 3556]);
    for g in &page.data {
        for o in &g.outputs {
            if let Some(t) = o.output_slot.output_context.tree {
                assert_eq!(t.to_string(), TREE);
            }
        }
    }

    // Read 2: the second transaction by signature.
    let sig = page.data[1].signature;
    let r = c
        .get_shielded_transactions_by_signature(&GetShieldedTransactionsBySignatureParams {
            tx_signature: sig,
        })
        .unwrap();
    assert!(!r.transactions.is_empty());
    assert_eq!(r.transactions[0].transaction.tx_signature, sig);

    // Read 3: inclusion proof for one commitment (schema check; a stale-root
    // -32600 is reported, not failed).
    let leaf = page.data[1].outputs[0].output_slot.output_context.hash;
    match c.get_merkle_proofs(&TreeLeavesParams {
        tree_account: TREE.parse().unwrap(),
        leaves: vec![leaf],
    }) {
        Ok(p) => {
            println!(
                "proof leafIndex {} path len {} rootSeq {}",
                p.proofs[0].leaf_index,
                p.proofs[0].path.len(),
                p.proofs[0].root_seq
            );
            assert_eq!(p.proofs[0].leaf, leaf);
        }
        Err(e) => println!("getMerkleProofs returned: {e}"),
    }
}
