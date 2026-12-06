//! Example Clawd Chain Anchor program (EXPERIMENTAL, not deployed).
//!
//! A per-owner CLAWD vault. Anyone can deposit; withdrawing requires the
//! owner's Ed25519 signature **and** a PQ key registry record for the owner
//! that commits to a key of the vault's required scheme (default Falcon /
//! FN-DSA-512). `verify_pq_key` additionally checks a Merkle inclusion proof
//! for one concrete PQ public key against the on-chain commitment.

use {anchor_lang::prelude::*, clawd_anchor_lang::prelude::*};

declare_id!("He7LC8f5WqY9mysYzxG6LL5NkpfuHNiE73twrVkwAntW");

pub const VAULT_SEED: &[u8] = b"vault";

#[program]
pub mod pq_gated_vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, required_scheme: u16) -> Result<()> {
        require!(
            SchemeId(required_scheme).is_registrable(),
            ClawdAnchorError::PqUnknownScheme
        );
        let vault = &mut ctx.accounts.vault;
        vault.owner = ctx.accounts.owner.key();
        vault.required_scheme = required_scheme;
        vault.bump = ctx.bumps.vault;
        vault.last_verified_slot = 0;
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        anchor_lang::system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                anchor_lang::system_program::Transfer {
                    from: ctx.accounts.payer.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            amount,
        )
    }

    /// Owner-only, PQ-gated. Keeps the vault rent-exempt.
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let vault = ctx.accounts.vault.to_account_info();
        let floor = Rent::get()?.minimum_balance(vault.data_len());
        let available = vault.lamports().saturating_sub(floor);
        require!(amount <= available, VaultError::InsufficientFunds);
        vault.sub_lamports(amount)?;
        ctx.accounts.owner.add_lamports(amount)?;
        msg!("withdrew {}", cluster::format_clawd_with_symbol(amount));
        Ok(())
    }

    /// Proves on chain that `key` is one of the owner's committed PQ keys.
    pub fn verify_pq_key(
        ctx: Context<VerifyPqKey>,
        scheme: u16,
        key: Vec<u8>,
        proof: Vec<u8>,
    ) -> Result<()> {
        let record = &ctx.accounts.pq.record;
        require!(
            record.verify_key(SchemeId(scheme), &key, &proof),
            ClawdAnchorError::PqInclusionProofInvalid
        );
        let slot = Clock::get()?.slot;
        ctx.accounts.vault.last_verified_slot = slot;
        emit!(PqKeyVerified {
            owner: record.authority,
            scheme,
            slot
        });
        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub owner: Pubkey,
    pub required_scheme: u16,
    pub bump: u8,
    pub last_verified_slot: u64,
}

#[event]
pub struct PqKeyVerified {
    pub owner: Pubkey,
    pub scheme: u16,
    pub slot: u64,
}

#[error_code]
pub enum VaultError {
    #[msg("Not enough CLAWD above the rent-exempt minimum")]
    InsufficientFunds,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = 8 + Vault::INIT_SPACE,
        seeds = [VAULT_SEED, owner.key().as_ref()],
        bump,
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut, seeds = [VAULT_SEED, vault.owner.as_ref()], bump = vault.bump)]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

/// The PQ-signer constraint spelled out, with the scheme check inline.
#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [VAULT_SEED, owner.key().as_ref()],
        bump = vault.bump,
        has_one = owner,
    )]
    pub vault: Account<'info, Vault>,
    #[account(
        seeds = [PQ_RECORD_SEED, owner.key().as_ref()],
        bump,
        seeds::program = PQ_REGISTRY_ID,
        constraint = pq_record.authority == owner.key() @ ClawdAnchorError::PqAuthorityMismatch,
        constraint = pq_record.has_scheme(SchemeId(vault.required_scheme))
            @ ClawdAnchorError::PqSchemeNotRegistered,
    )]
    pub pq_record: Account<'info, PqKeyRecord>,
}

/// The same check through the reusable `PqSigner` composite.
#[derive(Accounts)]
pub struct VerifyPqKey<'info> {
    pub pq: PqSigner<'info>,
    #[account(
        mut,
        seeds = [VAULT_SEED, pq.authority.key().as_ref()],
        bump = vault.bump,
        constraint = vault.owner == pq.authority.key() @ ClawdAnchorError::PqAuthorityMismatch,
    )]
    pub vault: Account<'info, Vault>,
}
