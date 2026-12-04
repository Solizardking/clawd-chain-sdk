//! Offline tests against the documented examples. No network.

use {
    clawd_privacy_rings::{rpc::*, *},
    serde_json::Value,
};

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn json(name: &str) -> Value {
    serde_json::from_slice(&fixture(name)).unwrap()
}

const TAG: &str = "5Vt1Mnq2b9ynV1EMXS564i5ZDuNudxm8ZG7yCXfH55M";
const SIG: &str =
    "5QVkeFTWxaAiwo1MBrDVvsLuLHoAfsvzXWz9pYDTUyFUkWipfVQ73XaUT74qfLau3HLyxsaoMRKWZGSmF6pdsfJf";
const TREE: &str = "777pvSGe5LaBd9nCczvE2FXEauiwtfGJ5XRpjKyniGor";

#[test]
fn request_bodies_match_documented_examples() {
    let p = GetEncryptedUtxosByTagsParams {
        tags: vec![TAG.parse().unwrap()],
        filters: Some(HistoryFilters::at_slot(467025494)),
        limit: Some(1),
        ..Default::default()
    };
    assert_eq!(
        request_body::<GetEncryptedUtxosByTags>("1", &p).unwrap(),
        json("getEncryptedUtxosByTags.request.json")
    );
    let p = GetShieldedTransactionsBySignatureParams {
        tx_signature: SIG.parse().unwrap(),
    };
    assert_eq!(
        request_body::<GetShieldedTransactionsBySignature>("1", &p).unwrap(),
        json("getShieldedTransactionsBySignature.request.json")
    );
    // Proof and nullifier requests: round-trip the documented params through our types.
    for (name, method) in [
        ("getMerkleProofs.request.json", "getMerkleProofs"),
        (
            "getNonInclusionProofs.request.json",
            "getNonInclusionProofs",
        ),
    ] {
        let doc = json(name);
        let params: TreeLeavesParams = serde_json::from_value(doc["params"].clone()).unwrap();
        let body = if method == "getMerkleProofs" {
            request_body::<GetMerkleProofs>("1", &params).unwrap()
        } else {
            request_body::<GetNonInclusionProofs>("1", &params).unwrap()
        };
        assert_eq!(body, doc);
    }
    let doc = json("getShieldedTransactionsByNullifiers.request.json");
    let params: GetShieldedTransactionsByNullifiersParams =
        serde_json::from_value(doc["params"].clone()).unwrap();
    assert_eq!(
        request_body::<GetShieldedTransactionsByNullifiers>("1", &params).unwrap(),
        doc
    );
}

#[test]
fn parses_encrypted_utxos_example() {
    let page =
        parse_response::<GetEncryptedUtxosByTags>(200, &fixture("getEncryptedUtxosByTags.json"))
            .unwrap();
    assert_eq!(page.pagination_token, None);
    assert_eq!(page.output_tree_id, Some(0));
    assert_eq!(page.data.len(), 1);
    let g = &page.data[0];
    assert_eq!(g.signature.to_string(), SIG);
    assert_eq!(g.slot, 467025494);
    let leaves: Vec<u64> = g
        .outputs
        .iter()
        .map(|o| o.output_slot.output_context.leaf_index)
        .collect();
    assert_eq!(leaves, vec![3555, 3556]);
    for o in &g.outputs {
        assert_eq!(o.output_slot.view_tag.to_string(), TAG);
        assert_eq!(o.output_slot.output_context.tree.unwrap().to_string(), TREE);
        assert_eq!(o.salt.as_ref().unwrap().0.len(), 16);
        assert!(!o.output_slot.payload.0.is_empty());
    }
}

#[test]
fn parses_history_examples() {
    for (name, by_nullifier) in [
        ("getShieldedTransactionsByTags.json", false),
        ("getShieldedTransactionsByNullifiers.json", true),
    ] {
        let body = fixture(name);
        let page = if by_nullifier {
            parse_response::<GetShieldedTransactionsByNullifiers>(200, &body).unwrap()
        } else {
            parse_response::<GetShieldedTransactionsByTags>(200, &body).unwrap()
        };
        assert!(!page.data.is_empty(), "{name}");
        for g in &page.data {
            for e in &g.events {
                assert_eq!(e.tx_signature, g.signature);
            }
        }
    }
    let r = parse_response::<GetShieldedTransactionsBySignature>(
        200,
        &fixture("getShieldedTransactionsBySignature.json"),
    )
    .unwrap();
    assert_eq!(r.transactions[0].transaction.tx_signature.to_string(), SIG);
    let u = parse_response::<GetUserRecords>(200, &fixture("getUserRecords.json")).unwrap();
    let rec = u.records[0].as_ref().unwrap();
    assert_eq!(rec.owner.to_string(), TAG);
    assert_eq!(rec.viewing_pubkey.0.len(), 33);
}

#[test]
fn parses_synthetic_proofs() {
    let m =
        parse_response::<GetMerkleProofs>(200, &fixture("synthetic-getMerkleProofs.json")).unwrap();
    assert_eq!(m.proofs[0].leaf_index, 3555);
    assert_eq!(m.proofs[0].path.len(), 2);
    let n = parse_response::<GetNonInclusionProofs>(
        200,
        &fixture("synthetic-getNonInclusionProofs.json"),
    )
    .unwrap();
    assert_eq!(n.proofs[0].high_element_index, 1);
}

#[test]
fn errors_are_checked_before_result_even_on_200() {
    let body = br#"{"jsonrpc":"2.0","id":"1","error":{"code":-32016,"message":"behind","data":{"contextSlot":467000000}},"result":{"context":{"slot":1,"blockTime":1},"records":[]}}"#;
    let err = parse_response::<GetUserRecords>(200, body).unwrap_err();
    match &err {
        SprError::Rpc {
            http_status: 200,
            error,
        } => {
            assert!(error.is_indexer_behind());
            assert_eq!(error.context_slot(), Some(467000000));
        }
        other => panic!("{other:?}"),
    }
    assert!(err.is_retryable());

    let body =
        br#"{"jsonrpc":"2.0","id":null,"error":{"code":-32601,"message":"path/method mismatch"}}"#;
    let err = parse_response::<GetUserRecords>(400, body).unwrap_err();
    assert!(
        matches!(&err, SprError::Rpc { http_status: 400, error } if error.code == RpcError::METHOD_NOT_FOUND)
    );
    assert!(!err.is_retryable());

    assert_eq!(
        parse_response::<GetUserRecords>(429, b"Too Many Requests").unwrap_err(),
        SprError::Http { status: 429 }
    );
    assert!(matches!(
        parse_response::<GetUserRecords>(200, b"{}"),
        Err(SprError::EmptyResponse)
    ));
}

#[test]
fn client_side_validation() {
    let empty = GetEncryptedUtxosByTagsParams::default();
    assert!(request_body::<GetEncryptedUtxosByTags>("1", &empty).is_err());
    let ring_only = GetEncryptedUtxosByTagsParams {
        ring_program_id: Some(TREE.parse().unwrap()),
        ..Default::default()
    };
    assert!(request_body::<GetEncryptedUtxosByTags>("1", &ring_only).is_ok());
    let bad_limit = GetEncryptedUtxosByTagsParams {
        tags: vec![TAG.parse().unwrap()],
        limit: Some(1001),
        ..Default::default()
    };
    assert!(request_body::<GetEncryptedUtxosByTags>("1", &bad_limit).is_err());
    let no_owners = GetUserRecordsParams { owners: vec![] };
    assert!(request_body::<GetUserRecords>("1", &no_owners).is_err());
    let no_leaves = TreeLeavesParams {
        tree_account: TREE.parse().unwrap(),
        leaves: vec![],
    };
    assert!(request_body::<GetMerkleProofs>("1", &no_leaves).is_err());
    assert_eq!(METHOD_NAMES.len(), 7);
}
