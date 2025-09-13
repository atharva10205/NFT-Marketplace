use anchor_lang::prelude::*;


pub mod state;
pub use state::*;

pub mod instructions;
pub use instructions::*;

declare_id!("GCpi3KXPJACha2wbEzc87PUvF3VsGhQ3BmL3YcoFZuHV");


#[program]
pub mod atharva_nft_marketplace {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>,name: String, fee: u16) -> Result<()> {
        ctx.accounts.init(name, fee, &ctx.bumps)?;
        Ok(())
    }
}
