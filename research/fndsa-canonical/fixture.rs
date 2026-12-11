//! Test-only fixtures for pinned FN-DSA reference and Lean verifier comparison.
//! No production keys, RPC calls, signing service or asset operations.
use fn_dsa::{DomainContext, KeyPairGenerator, KeyPairGeneratorStandard, SigningKey, SigningKeyStandard, VerifyingKey, VerifyingKeyStandard, FN_DSA_LOGN_512, HASH_ID_RAW, sign_key_size, vrfy_key_size, signature_size};
use rand_chacha::{ChaCha20Rng, rand_core::SeedableRng};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const CTX: &[u8] = b"CLAWD-PQ-AUTH-V1";
fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
fn unhex(s: &str) -> Vec<u8> { (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2],16).unwrap()).collect() }
fn keygen(rng: &mut ChaCha20Rng) -> (Vec<u8>, Vec<u8>) {
    let mut sk=vec![0;sign_key_size(FN_DSA_LOGN_512)];
    let mut pk=vec![0;vrfy_key_size(FN_DSA_LOGN_512)];
    KeyPairGeneratorStandard::default().keygen(FN_DSA_LOGN_512,rng,&mut sk,&mut pk);
    (sk,pk)
}
fn add(v: &mut Vec<Value>, name: &str, pk: &[u8], sig: &[u8], ctx: &[u8], msg: &[u8], expect: bool) {
    let got=VerifyingKeyStandard::decode(pk).is_some_and(|vk| vk.verify(sig,&DomainContext(ctx),&HASH_ID_RAW,msg));
    assert_eq!(got,expect,"reference verdict: {name}");
    v.push(json!({"name":name,"pk":hex(pk),"sig":hex(sig),"ctx":hex(ctx),"msg":hex(msg),"expect":expect}));
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(),3,"fixture path and output path");
    let mut msg=unhex(std::fs::read_to_string(&args[1]).unwrap().trim());
    assert_eq!(msg.len(),371);
    assert_eq!(&msg[..19],b"CLAWD-PQ-AUTH-V1\x01\x00\x01");
    // Public deterministic seed for disposable synthetic fixtures only.
    let mut rng=ChaCha20Rng::from_seed(Sha256::digest(b"CLAWD public test fixtures only v1").into());
    let (sk,pk)=keygen(&mut rng);
    let (_,other_pk)=keygen(&mut rng);
    // Bind actual fixture key digest; other context identifiers are synthetic.
    msg[211..243].copy_from_slice(&Sha256::digest(&pk));
    let mut signer=SigningKeyStandard::decode(&sk).expect("test key");
    let mut sig=vec![0;signature_size(FN_DSA_LOGN_512)];
    signer.sign(&mut rng,&DomainContext(CTX),&HASH_ID_RAW,&msg,&mut sig).expect("test signature");
    assert_eq!((pk.len(),sig.len(),CTX.len(),msg.len()),(897,666,16,371));
    let mut v=Vec::new();
    add(&mut v,"canonical-v1",&pk,&sig,CTX,&msg,true);
    for (name,offset) in [("domain",0),("scheme",16),("operation",18),("network",19),("gate",51),("vault",83),("owner",115),("recipient",147),("commitment",179),("key-digest",211),("verifier",243),("verifier-digest",275),("incarnation",307),("amount",339),("epoch",347),("nonce",355),("expiry",363)] {
        let mut changed=msg.clone(); changed[offset]^=1;
        add(&mut v,name,&pk,&sig,CTX,&changed,false);
    }
    add(&mut v,"wrong-context",&pk,&sig,b"CLAWD-PQ-AUTH-V2",&msg,false);
    add(&mut v,"wrong-key",&other_pk,&sig,CTX,&msg,false);
    add(&mut v,"truncated-message",&pk,&sig,CTX,&msg[..370],false);
    let mut extended=msg.clone(); extended.push(0);
    add(&mut v,"extended-message",&pk,&sig,CTX,&extended,false);
    let mut bad=sig.clone(); bad[20]^=1;
    add(&mut v,"changed-signature",&pk,&bad,CTX,&msg,false);
    println!("Reference checked {} synthetic canonical authorization vectors",v.len());
    std::fs::write(&args[2],serde_json::to_string_pretty(&json!({"generator":"CLAWD offline canonical conformance, fn-dsa 0.4.0","vectors":v,"stages":[]})).unwrap()).unwrap();
}
