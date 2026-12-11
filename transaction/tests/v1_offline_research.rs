//! Offline size and structural compatibility only.
//! Inert bytes, synthetic addresses, zero signatures; never a valid authorization.
#![cfg(all(feature = "wincode", feature = "verify"))]

use solana_address::Address;
use solana_hash::Hash;
use solana_instruction::Instruction;
use solana_message::{v1::{Message, TransactionConfig}, VersionedMessage};
use solana_transaction::versioned::{sanitized::SanitizedVersionedTransaction, TransactionVersion, VersionedTransaction};

#[test]
fn inert_large_payload_v1_roundtrip() {
    let payer = Address::new_from_array([1; 32]);
    let program = Address::new_from_array([2; 32]);
    let payload = vec![0u8; 1951];
    let instruction = Instruction { program_id: program, accounts: vec![], data: payload.clone() };
    let msg = Message::try_compile_with_config(
        &payer, &[instruction], Hash::default(),
        TransactionConfig::empty().with_compute_unit_limit(800_000),
    ).expect("synthetic v1 message");
    let tx = VersionedTransaction::new_unsigned(VersionedMessage::V1(msg));
    assert_eq!(tx.version(), TransactionVersion::Number(1));
    assert!(!tx.is_signed());
    let bytes = wincode::serialize(&tx).expect("serialize");
    assert_eq!(bytes.len(), 2129, "complete unsigned envelope including signature slot");
    assert_eq!(bytes[0], 129);
    assert!(bytes.len() > 1232 && bytes.len() <= 4096);
    let decoded: VersionedTransaction = wincode::deserialize(&bytes).expect("deserialize");
    assert_eq!(decoded, tx);
    assert_eq!(decoded.message.instructions()[0].data, payload);
    assert_eq!(wincode::serialize(&decoded).unwrap(), bytes);
    decoded.sanitize().expect("structural validation");
    let sanitized = SanitizedVersionedTransaction::try_new(decoded.clone()).expect("structural wrapper");
    assert_eq!(sanitized.get_message().message, decoded.message);
    assert!(decoded.verify_and_hash_message().is_err(), "zero signatures must never authenticate");
    assert!(sanitized.verify_and_hash_message().is_err(), "sanitized does not mean signed");
    assert!(wincode::deserialize::<VersionedTransaction>(&bytes[..bytes.len()-1]).is_err());
    println!("offline_v1_serialized_bytes={} payload_bytes=1951 legacy_excess={} v1_headroom={} signed=false runtime_executed=false", bytes.len(), bytes.len()-1232, 4096-bytes.len());
}
