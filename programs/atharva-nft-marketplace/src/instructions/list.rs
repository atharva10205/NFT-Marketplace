use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    metadata::{Metadata, MetadataAccount, MasterEditionAccount},
    token_interface::{TokenInterface, Mint, TokenAccount, TransferChecked, transfer_checked},
};
use crate::{Listing, Marketplace};

impl<'info> List<'info> {
    pub fn create_listing(&mut self, price: u64, bump: &ListBumps) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct List<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        seeds = [b"marketplace", marketplace.name.as_bytes()],
        bump = marketplace.bump
    )]
    pub marketplace: Account<'info, Marketplace>,

    pub maker_minted_nft_address: InterfaceAccount<'info , Mint>,

    #[account(
        mut,
        associated_token::mint = maker_minted_nft_address,
        associated_token::authority = signer
    )]
    pub maker_associated_token_account: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,

    #[account(
        init,
        payer=signer,
        seeds = [marketplace.key().as_ref(), maker_minted_nft_address.key().as_ref()],
        bump,
        space = Listing::INIT_SPACE
    )]
    pub listing_data: Account<'info , Listing>,
    pub system_program: Program<'info, System>,

    #[account(
        init,
        payer = signer,
        associated_token::mint = maker_minted_nft_address,
        associated_token::authority = listing_data
    )]
    pub vault:InterfaceAccount<'info , TokenAccount>,

    #[account(
        
    )]
    pub metadata:Account<'info ,MetadataAccount>

}
