//! End-to-end: the real PQ key registry program and the pq-gated-vault
//! program, both as SBF binaries, in LiteSVM. Build them first:
//!
//! ```sh
//! cargo-build-sbf --manifest-path ../clawd-pq-key-registry-program/Cargo.toml   # from anchor/: ../target/deploy
//! cargo-build-sbf --manifest-path programs/pq-gated-vault/Cargo.toml            # anchor/target/deploy
//! ```

use {
    anchor_lang::{prelude::Pubkey, AccountDeserialize, InstructionData, ToAccountMetas},
    clawd_anchor_lang::{
        error::ClawdAnchorError,
        pq::{instruction as reg, pq_record_address, PqKeyRecord, SchemeId, PQ_REGISTRY_ID},
        pq_registry_interface::{authority_commitment, commitment::inclusion_proof, PqPublicKey},
    },
    litesvm::LiteSVM,
    pq_gated_vault::{accounts, instruction, Vault, VAULT_SEED},
    solana_keypair::Keypair,
    solana_signer::Signer,
    solana_transaction::Transaction,
};

const REGISTRY_SO: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../target/deploy/clawd_pq_key_registry_program.so"
);
const VAULT_SO: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../target/deploy/pq_gated_vault.so"
);
const CLAWD: u64 = 1_000_000_000;

type Ix = anchor_lang::solana_program::instruction::Instruction;

struct Env {
    svm: LiteSVM,
    owner: Keypair,
}

impl Env {
    fn new() -> Self {
        for so in [REGISTRY_SO, VAULT_SO] {
            assert!(
                std::path::Path::new(so).exists(),
                "missing {so}: build it with cargo-build-sbf (see file header)"
            );
        }
        let mut svm = LiteSVM::new();
        svm.add_program_from_file(PQ_REGISTRY_ID, REGISTRY_SO)
            .unwrap();
        svm.add_program_from_file(pq_gated_vault::ID, VAULT_SO)
            .unwrap();
        let owner = Keypair::new();
        svm.airdrop(&owner.pubkey(), 100 * CLAWD).unwrap();
        Env { svm, owner }
    }

    fn send(
        &mut self,
        ixs: &[Ix],
        signers: &[&Keypair],
    ) -> Result<Vec<String>, (String, Vec<String>)> {
        let tx = Transaction::new_signed_with_payer(
            ixs,
            Some(&signers[0].pubkey()),
            signers,
            self.svm.latest_blockhash(),
        );
        let r = self.svm.send_transaction(tx);
        self.svm.expire_blockhash();
        match r {
            Ok(m) => Ok(m.logs),
            Err(f) => Err((format!("{:?}", f.err), f.meta.logs)),
        }
    }

    fn vault(&self, owner: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[VAULT_SEED, owner.as_ref()], &pq_gated_vault::ID).0
    }

    fn init(&mut self, scheme: SchemeId) {
        let owner = self.owner.insecure_clone();
        let ix = Ix {
            program_id: pq_gated_vault::ID,
            accounts: accounts::Initialize {
                owner: owner.pubkey(),
                vault: self.vault(&owner.pubkey()),
                system_program: anchor_lang::system_program::ID,
            }
            .to_account_metas(None),
            data: instruction::Initialize {
                required_scheme: scheme.0,
            }
            .data(),
        };
        self.send(&[ix], &[&owner]).unwrap();
        let ix = Ix {
            program_id: pq_gated_vault::ID,
            accounts: accounts::Deposit {
                payer: owner.pubkey(),
                vault: self.vault(&owner.pubkey()),
                system_program: anchor_lang::system_program::ID,
            }
            .to_account_metas(None),
            data: instruction::Deposit { amount: 10 * CLAWD }.data(),
        };
        self.send(&[ix], &[&owner]).unwrap();
    }

    fn withdraw_ix(&self, signer: &Pubkey, record_owner: &Pubkey, amount: u64) -> Ix {
        Ix {
            program_id: pq_gated_vault::ID,
            accounts: accounts::Withdraw {
                owner: *signer,
                vault: self.vault(signer),
                pq_record: pq_record_address(record_owner).0,
            }
            .to_account_metas(None),
            data: instruction::Withdraw { amount }.data(),
        }
    }

    fn register(&mut self, who: &Keypair, keys: &[PqPublicKey]) {
        let commitment = authority_commitment(&who.pubkey().to_bytes(), keys).unwrap();
        let schemes = keys.iter().map(|k| k.scheme).collect();
        let ix = reg::register(&who.pubkey(), commitment, schemes).unwrap();
        self.send(&[ix], &[who]).unwrap();
    }
}

fn falcon_key() -> PqPublicKey {
    PqPublicKey {
        scheme: SchemeId::FN_DSA_512,
        key: (0..897u32).map(|i| (i * 7 % 256) as u8).collect(),
    }
}
fn slh_key() -> PqPublicKey {
    PqPublicKey {
        scheme: SchemeId::SLH_DSA_SHA2_128S,
        key: (0..32u32).map(|i| (0xa1 + 7 * i) as u8).collect(),
    }
}

fn custom_code(e: &str) -> Option<u32> {
    e.split("Custom(").nth(1)?.split(')').next()?.parse().ok()
}

#[test]
fn withdraw_requires_registered_falcon_key() {
    let mut env = Env::new();
    env.init(SchemeId::FN_DSA_512);
    let owner = env.owner.insecure_clone();

    // No registry record yet: Anchor rejects the uninitialized account.
    let ix = env.withdraw_ix(&owner.pubkey(), &owner.pubkey(), CLAWD);
    let (err, _) = env.send(&[ix], &[&owner]).unwrap_err();
    assert_eq!(
        custom_code(&err),
        Some(3012),
        "AccountNotInitialized, got {err}"
    );

    // Register a Falcon-512 + SLH-DSA key set in the real registry program.
    env.register(&owner, &[falcon_key(), slh_key()]);
    let rec_acc = env
        .svm
        .get_account(&pq_record_address(&owner.pubkey()).0)
        .unwrap();
    assert_eq!(rec_acc.owner, PQ_REGISTRY_ID);
    let rec = PqKeyRecord::try_deserialize(&mut rec_acc.data.as_slice()).unwrap();
    assert_eq!(rec.schemes, vec![0x0001, 0x0010]);

    let before = env.svm.get_balance(&owner.pubkey()).unwrap();
    let ix = env.withdraw_ix(&owner.pubkey(), &owner.pubkey(), 3 * CLAWD);
    let logs = env.send(&[ix], &[&owner]).unwrap();
    assert!(
        logs.iter().any(|l| l.contains("withdrew 3 CLAWD")),
        "{logs:#?}"
    );
    let after = env.svm.get_balance(&owner.pubkey()).unwrap();
    assert_eq!(after, before + 3 * CLAWD - 5_000);

    // Can't drain below rent-exempt.
    let ix = env.withdraw_ix(&owner.pubkey(), &owner.pubkey(), 7 * CLAWD + 1);
    let (err, _) = env.send(&[ix], &[&owner]).unwrap_err();
    assert_eq!(custom_code(&err), Some(6000), "{err}");
}

#[test]
fn wrong_scheme_is_rejected() {
    let mut env = Env::new();
    env.init(SchemeId::FN_DSA_512);
    let owner = env.owner.insecure_clone();
    env.register(&owner, &[slh_key()]); // SLH-DSA only, vault wants Falcon
    let ix = env.withdraw_ix(&owner.pubkey(), &owner.pubkey(), CLAWD);
    let (err, _) = env.send(&[ix], &[&owner]).unwrap_err();
    assert_eq!(
        custom_code(&err),
        Some(u32::from(ClawdAnchorError::PqSchemeNotRegistered)),
        "{err}"
    );
}

#[test]
fn someone_elses_record_is_rejected() {
    let mut env = Env::new();
    env.init(SchemeId::FN_DSA_512);
    let owner = env.owner.insecure_clone();
    let other = Keypair::new();
    env.svm.airdrop(&other.pubkey(), 10 * CLAWD).unwrap();
    env.register(&other, &[falcon_key()]);
    // Owner signs but passes the other wallet's record: seeds check fails.
    let ix = env.withdraw_ix(&owner.pubkey(), &other.pubkey(), CLAWD);
    let (err, _) = env.send(&[ix], &[&owner]).unwrap_err();
    assert_eq!(custom_code(&err), Some(2006), "ConstraintSeeds, got {err}");
}

#[test]
fn removed_record_revokes_access() {
    let mut env = Env::new();
    env.init(SchemeId::FN_DSA_512);
    let owner = env.owner.insecure_clone();
    env.register(&owner, &[falcon_key()]);
    let ix = env.withdraw_ix(&owner.pubkey(), &owner.pubkey(), CLAWD);
    env.send(&[ix], &[&owner]).unwrap();
    env.send(&[reg::remove(&owner.pubkey())], &[&owner])
        .unwrap();
    let ix = env.withdraw_ix(&owner.pubkey(), &owner.pubkey(), CLAWD);
    let (err, _) = env.send(&[ix], &[&owner]).unwrap_err();
    assert_eq!(custom_code(&err), Some(3012), "{err}");
}

#[test]
fn verify_pq_key_checks_inclusion_proof_on_chain() {
    let mut env = Env::new();
    env.init(SchemeId::FN_DSA_512);
    let owner = env.owner.insecure_clone();
    let keys = vec![falcon_key(), slh_key()];
    env.register(&owner, &keys);
    let proof = inclusion_proof(&keys, 1).unwrap().to_bytes();
    let vault = env.vault(&owner.pubkey());
    env.svm.warp_to_slot(42);

    let mk = |key: Vec<u8>, proof: Vec<u8>| Ix {
        program_id: pq_gated_vault::ID,
        accounts: accounts::VerifyPqKey {
            pq: clawd_anchor_lang::pq::__client_accounts_pq_signer::PqSigner {
                authority: owner.pubkey(),
                record: pq_record_address(&owner.pubkey()).0,
            },
            vault,
        }
        .to_account_metas(None),
        data: instruction::VerifyPqKey {
            scheme: SchemeId::SLH_DSA_SHA2_128S.0,
            key,
            proof,
        }
        .data(),
    };

    let good = mk(slh_key().key, proof.clone());
    let logs = env.send(&[good], &[&owner]).unwrap();
    assert!(
        logs.iter().any(|l| l.starts_with("Program data:")),
        "event emitted"
    );
    let v = env.svm.get_account(&vault).unwrap();
    let v = Vault::try_deserialize(&mut v.data.as_slice()).unwrap();
    assert_eq!(v.owner, owner.pubkey());
    assert_eq!(v.last_verified_slot, 42);

    let mut forged = slh_key().key;
    forged[5] ^= 0xff;
    let (err, _) = env.send(&[mk(forged, proof)], &[&owner]).unwrap_err();
    assert_eq!(
        custom_code(&err),
        Some(u32::from(ClawdAnchorError::PqInclusionProofInvalid)),
        "{err}"
    );
}
