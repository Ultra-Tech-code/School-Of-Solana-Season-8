//-------------------------------------------------------------------------------
///
/// TASK: Implement the withdraw functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the vault is not locked
/// - Verify that the vault has enough balance to withdraw
/// - Transfer lamports from vault to vault authority
/// - Emit a withdraw event after successful transfer
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::WithdrawEvent;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    // TODO: Add required accounts and constraints
    #[account(
        mut,
        constraint = vault_authority.key() == vault.vault_authority
    )]
    pub vault_authority: Signer<'info>,
    
    #[account(mut)]
    pub vault: Account<'info, Vault>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    // TODO: Implement withdraw functionality
    let vault = &mut ctx.accounts.vault;
    
    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    let vault_info = vault.to_account_info();
    let vault_authority_info = ctx.accounts.vault_authority.to_account_info();

    let vault_balance = vault_info.lamports();


     if vault_balance < amount {
        return Err(VaultError::InsufficientBalance.into());
    }


    **vault_info.try_borrow_mut_lamports()? -= amount;
    **vault_authority_info.try_borrow_mut_lamports()? += amount;

    emit!(WithdrawEvent {
    amount,
    vault_authority: vault.vault_authority,
    vault: vault.key(),
    });

    Ok(())
}