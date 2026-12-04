//! Pure reference model of the registry program. It does not touch
//! accounts or lamports; it computes the next record state and the lamport
//! movement a real program must perform. A future native program (or BPF
//! program) should be tested against this model.

use {
    crate::{
        find_record_address, instruction::RegistryInstruction, state::RegistryRecord, RegistryError,
    },
    solana_address::Address,
};

/// Inputs the runtime would provide.
#[derive(Clone, Debug)]
pub struct Context<'a> {
    /// Account 0.
    pub authority: Address,
    /// Whether account 0 signed the transaction (Ed25519).
    pub authority_signed: bool,
    /// Account 1.
    pub record_address: Address,
    /// Current record data, `None` if the account is empty/unowned.
    pub record: Option<&'a RegistryRecord>,
    /// Deposit the program requires (from the Rent sysvar).
    pub required_deposit: u64,
    /// Lamports the authority can pay.
    pub authority_lamports: u64,
    /// Current slot.
    pub slot: u64,
}

/// Outcome of applying an instruction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Create the record, moving `deposit` lamports from authority to record.
    Created {
        record: RegistryRecord,
        deposit: u64,
    },
    /// Overwrite the record data; no lamports move.
    Updated { record: RegistryRecord },
    /// Close the record, refunding `refund` lamports to the authority.
    Closed { refund: u64 },
}

/// Applies `ix` under `ctx`.
pub fn apply(ix: &RegistryInstruction, ctx: &Context<'_>) -> Result<Effect, RegistryError> {
    if !ctx.authority_signed {
        return Err(RegistryError::MissingAuthoritySignature);
    }
    if find_record_address(&ctx.authority).0 != ctx.record_address {
        return Err(RegistryError::WrongRecordAddress);
    }
    let check_owner = |r: &RegistryRecord| {
        if r.authority == ctx.authority.to_bytes() {
            Ok(())
        } else {
            Err(RegistryError::AuthorityMismatch)
        }
    };
    match ix {
        RegistryInstruction::Register {
            commitment,
            schemes,
        } => {
            if ctx.record.is_some() {
                return Err(RegistryError::AlreadyRegistered);
            }
            if ctx.authority_lamports < ctx.required_deposit {
                return Err(RegistryError::InsufficientDeposit);
            }
            let record = RegistryRecord {
                authority: ctx.authority.to_bytes(),
                commitment: *commitment,
                schemes: schemes.clone(),
                deposit_lamports: ctx.required_deposit,
                registered_slot: ctx.slot,
                updated_slot: ctx.slot,
            };
            record.pack()?;
            Ok(Effect::Created {
                record,
                deposit: ctx.required_deposit,
            })
        }
        RegistryInstruction::Replace {
            commitment,
            schemes,
        } => {
            let old = ctx.record.ok_or(RegistryError::NotRegistered)?;
            check_owner(old)?;
            let record = RegistryRecord {
                commitment: *commitment,
                schemes: schemes.clone(),
                updated_slot: ctx.slot,
                ..old.clone()
            };
            record.pack()?;
            Ok(Effect::Updated { record })
        }
        RegistryInstruction::Remove => {
            let old = ctx.record.ok_or(RegistryError::NotRegistered)?;
            check_owner(old)?;
            Ok(Effect::Closed {
                refund: old.deposit_lamports,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use {super::*, crate::SchemeId};

    #[test]
    fn lifecycle() {
        let authority = Address::new_from_array([0x11; 32]);
        let (pda, _) = find_record_address(&authority);
        let mut ctx = Context {
            authority,
            authority_signed: true,
            record_address: pda,
            record: None,
            required_deposit: 1_726_080,
            authority_lamports: 10_000_000,
            slot: 100,
        };
        let reg = RegistryInstruction::Register {
            commitment: [3; 32],
            schemes: vec![SchemeId::SLH_DSA_SHA2_128S],
        };
        let Effect::Created { record, deposit } = apply(&reg, &ctx).unwrap() else {
            panic!()
        };
        assert_eq!(deposit, 1_726_080);

        ctx.record = Some(&record);
        assert_eq!(apply(&reg, &ctx), Err(RegistryError::AlreadyRegistered));

        ctx.slot = 200;
        let rep = RegistryInstruction::Replace {
            commitment: [4; 32],
            schemes: vec![SchemeId::FN_DSA_512, SchemeId::SLH_DSA_SHA2_128S],
        };
        let Effect::Updated { record: r2 } = apply(&rep, &ctx).unwrap() else {
            panic!()
        };
        assert_eq!((r2.registered_slot, r2.updated_slot), (100, 200));

        ctx.record = Some(&r2);
        assert_eq!(
            apply(&RegistryInstruction::Remove, &ctx).unwrap(),
            Effect::Closed { refund: 1_726_080 }
        );

        let unsigned = Context {
            authority_signed: false,
            ..ctx.clone()
        };
        assert_eq!(
            apply(&RegistryInstruction::Remove, &unsigned),
            Err(RegistryError::MissingAuthoritySignature)
        );
        let wrong_pda = Context {
            record_address: Address::new_from_array([0; 32]),
            ..ctx.clone()
        };
        assert_eq!(
            apply(&RegistryInstruction::Remove, &wrong_pda),
            Err(RegistryError::WrongRecordAddress)
        );
    }
}
