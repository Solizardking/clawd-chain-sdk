//! Deterministic synthetic commitment observations; host-side only.
use clawd_pq_key_registry_interface::{
    authority_commitment, commitment::merkle_root, leaf_hash, PqPublicKey, SchemeId,
};

#[test]
fn commitment_agreement() {
    let raw = std::fs::read_to_string(
        std::env::var_os("CLAWD_COMMITMENT_DOMAIN").expect("Lean output path")
    ).expect("read Lean output");
    let mut rows = raw.lines();
    let ids = [1u16, 16, 17, 32];
    let lengths = [897usize, 32, 32, 1312];
    let mut count = 0;
    let mut leaf_count = 0;
    for mask in 1usize..16 {
        for seed in 0usize..16 {
            let keys: Vec<_> = (0..4).filter(|&i| mask & (1 << i) != 0)
                .map(|i| PqPublicKey {
                    scheme: SchemeId(ids[i]),
                    key: (0..lengths[i]).map(|j| (seed * 17 + i * 31 + j) as u8).collect(),
                }).collect();
            let authority = std::array::from_fn(|j| (seed * 13 + j) as u8);
            let mut fields = vec![mask.to_string(), seed.to_string()];
            fields.extend(keys.iter().map(|k| hex::encode(leaf_hash(k))));
            fields.push(hex::encode(merkle_root(&keys).expect("synthetic root")));
            fields.push(hex::encode(authority_commitment(&authority, &keys).expect("synthetic commitment")));
            let expected = fields.join(",");
            assert_eq!(rows.next(), Some(expected.as_str()), "commitment row differs");
            count += 1;
            leaf_count += keys.len();
        }
    }
    assert!(rows.next().is_none(), "extra Lean output");
    assert_eq!(count, 240);
    assert_eq!(leaf_count, 512);
    println!("COMMITMENT CONFORMANCE: 240/240 synthetic sets matched; 512 leaf observations");
}
