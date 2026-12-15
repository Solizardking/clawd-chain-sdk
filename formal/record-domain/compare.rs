//! Finite host-side comparison of valid synthetic registry records.
use clawd_pq_key_registry_interface::{state::RegistryRecord, SchemeId};

#[test]
fn record_serialization_agreement() {
    let path = std::env::var_os("CLAWD_RECORD_DOMAIN").expect("Lean output path");
    let raw = std::fs::read_to_string(path).expect("read Lean output");
    let mut rows = raw.lines();
    let ids = [1u16, 16, 17, 32];
    let bounds = [0u64, 1, 255, 256, u32::MAX as u64, 1u64 << 32, u64::MAX];
    let authority = std::array::from_fn(|i| i as u8);
    let commitment = std::array::from_fn(|i| 255 - i as u8);
    let mut count = 0;
    for mask in 1u8..16 {
        let schemes: Vec<_> = ids.iter().enumerate()
            .filter_map(|(i, &id)| ((mask & (1 << i)) != 0).then_some(SchemeId(id)))
            .collect();
        for deposit in bounds {
            for registered_slot in bounds {
                for updated_slot in bounds {
                    let record = RegistryRecord {
                        authority, commitment, schemes: schemes.clone(),
                        deposit_lamports: deposit, registered_slot, updated_slot,
                    };
                    let bytes = record.pack().expect("pack synthetic record");
                    assert_eq!(bytes.len(), 120);
                    let expected = hex::encode(bytes);
                    assert_eq!(rows.next(), Some(expected.as_str()), "record bytes differ");
                    assert_eq!(RegistryRecord::unpack(&bytes).expect("unpack"), record);
                    count += 1;
                }
            }
        }
    }
    assert!(rows.next().is_none(), "extra Lean output");
    assert_eq!(count, 5145);
    println!("RECORD SERIALIZATION: 5145/5145 synthetic records matched");
}
