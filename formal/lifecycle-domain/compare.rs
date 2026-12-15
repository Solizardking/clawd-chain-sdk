//! Successful synthetic reference-model lifecycles only.
use clawd_pq_key_registry_interface::{
    find_record_address, instruction::RegistryInstruction, processor::{apply, Context, Effect}, SchemeId,
};
use solana_address::Address;

#[test]
fn compare_reference_lifecycles() {
    let raw = std::fs::read_to_string(
        std::env::var_os("CLAWD_LIFECYCLE_DOMAIN").expect("Lean output path")
    ).expect("read Lean output");
    let mut rows = raw.lines();
    let ids = [1u16, 16, 17, 32];
    let mut count = 0;
    for mask in 1usize..16 {
        for seed in 0u64..4 {
            let a = Address::new_from_array([(seed + 1) as u8; 32]);
            let (p, _) = find_record_address(&a);
            let schemes: Vec<_> = (0..4).filter(|&i| mask & (1 << i) != 0)
                .map(|i| SchemeId(ids[i])).collect();
            let rent = 1000 + seed * 100;
            let initial = 10000 + seed * 1000;
            let slot = 100 + seed * 10;
            let ctx = Context {
                authority: a, authority_signed: true, record_address: p, record: None,
                required_deposit: rent, record_lamports: 0, authority_lamports: initial, slot,
            };
            let reg = RegistryInstruction::Register { commitment: [42; 32], schemes: schemes.clone() };
            let Effect::Created { record: r1, deposit } = apply(&reg, &ctx).expect("register") else {
                panic!("expected create");
            };
            let ctx1 = Context { record: Some(&r1), record_lamports: deposit,
                authority_lamports: initial - deposit, slot: slot + 1, ..ctx.clone() };
            let rep = RegistryInstruction::Replace { commitment: [43; 32], schemes };
            let Effect::Updated { record: r2 } = apply(&rep, &ctx1).expect("replace") else {
                panic!("expected update");
            };
            let ctx2 = Context { record: Some(&r2), slot: slot + 2, ..ctx1.clone() };
            let Effect::Closed { refund } = apply(&RegistryInstruction::Remove, &ctx2).expect("remove") else {
                panic!("expected close");
            };
            let final_authority = ctx2.authority_lamports + refund;
            let final_record = ctx2.record_lamports - refund;
            assert_eq!(final_authority, initial);
            assert_eq!(final_record, 0);
            let row = format!("{mask},{seed},{},{deposit},{},{},{final_authority},{final_record}",
                hex::encode(r1.pack().expect("pack")), hex::encode(r2.pack().expect("pack")), ctx2.record_lamports);
            assert_eq!(rows.next(), Some(row.as_str()), "reference model observations differ");
            count += 1;
        }
    }
    assert!(rows.next().is_none(), "extra Lean rows");
    assert_eq!(count, 60);
    println!("LIFECYCLE CONFORMANCE: 60/60 synthetic lifecycles; 180 successful transitions");
}
