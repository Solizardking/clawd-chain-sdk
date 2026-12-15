//! Offline deterministic positive fixture; no keys, wallet or network.
use clawd_pq_key_registry_interface::{
    find_record_address, instruction::RegistryInstruction,
    processor::{apply, Context, Effect}, state::RegistryRecord, SchemeId, PROGRAM_ID,
};
use solana_address::Address;

#[test]
fn export_synthetic_replace() {
    let dir = std::path::PathBuf::from(std::env::var_os("CLAWD_P52_FIXTURE").expect("fixture directory"));
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, bytes: &[u8]| std::fs::write(dir.join(name), bytes).unwrap();
    let authority = Address::new_from_array([17; 32]);
    let (pda, _) = find_record_address(&authority);
    let old = RegistryRecord {
        authority: authority.to_bytes(),
        commitment: [42; 32],
        schemes: vec![SchemeId::FN_DSA_512],
        deposit_lamports: 1_726_080,
        registered_slot: 100,
        updated_slot: 100,
    };
    let ix = RegistryInstruction::Replace {
        commitment: [43; 32],
        schemes: vec![SchemeId::FN_DSA_512, SchemeId::SLH_DSA_SHA2_128S],
    };
    let ctx = Context {
        authority, authority_signed: true, record_address: pda, record: Some(&old),
        required_deposit: 1_726_080, record_lamports: 1_726_080,
        authority_lamports: 10_000_000, slot: 200,
    };
    let Effect::Updated { record } = apply(&ix, &ctx).expect("reference success") else {
        panic!("expected updated effect");
    };
    write("authority.bin", &authority.to_bytes());
    write("record-address.bin", &pda.to_bytes());
    write("program-id.bin", &PROGRAM_ID.to_bytes());
    write("old-record.bin", &old.pack().unwrap());
    write("instruction.bin", &ix.pack().unwrap());
    write("expected-record.bin", &record.pack().unwrap());
    println!("SYNTHETIC REPLACE: historical reference fixture exported");
}
