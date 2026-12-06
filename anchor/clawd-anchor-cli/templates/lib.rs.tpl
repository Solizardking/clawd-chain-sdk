//! {{kebab}}: a Clawd Chain Anchor program. `bump` is open to anyone;
//! `guarded_bump` needs a signer with a Falcon (FN-DSA-512) key in the
//! Clawd Chain PQ key registry.

use {anchor_lang::prelude::*, clawd_anchor_lang::prelude::*};

declare_id!("{{program_id}}");

#[program]
pub mod {{snake}} {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.counter.count = 0;
        Ok(())
    }

    pub fn bump(ctx: Context<Bump>) -> Result<()> {
        ctx.accounts.counter.count += 1;
        Ok(())
    }

    pub fn guarded_bump(ctx: Context<GuardedBump>) -> Result<()> {
        ctx.accounts.pq.require_scheme(SchemeId::FN_DSA_512)?;
        ctx.accounts.counter.count += 100;
        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct Counter {
    pub count: u64,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(init, payer = payer, space = 8 + Counter::INIT_SPACE)]
    pub counter: Account<'info, Counter>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Bump<'info> {
    #[account(mut)]
    pub counter: Account<'info, Counter>,
}

#[derive(Accounts)]
pub struct GuardedBump<'info> {
    pub pq: PqSigner<'info>,
    #[account(mut)]
    pub counter: Account<'info, Counter>,
}
