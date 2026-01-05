//-------------------------------------------------------------------------------
///
/// TASK: Implement the deposit functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the user has enough balance to deposit
/// - Verify that the vault is not locked
/// - Transfer lamports from user to vault using CPI (Cross-Program Invocation)
/// - Emit a deposit event after successful transfer
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use anchor_lang::solana_program::system_instruction::transfer;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::DepositEvent;

#[derive(Accounts)]
pub struct Deposit<'info> {
    // TODO: Add required accounts and constraints
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut)]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

pub fn _deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    // TODO: Implement deposit functionality
    let user_info = &mut ctx.accounts.user;
    let vault = &mut ctx.accounts.vault;

    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }


    let user_balance = user_info.lamports();
    if user_balance < amount {
        return Err(VaultError::InsufficientBalance.into());
    }

    let vault_info = vault.to_account_info();

    invoke(
        &transfer(
            &user_info.key(),
            &vault_info.key(),
            amount,
        ),
        &[
            user_info.to_account_info(),
            vault_info.clone(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    emit!(DepositEvent {
        amount: amount,
        user: user_info.key(),
        vault: vault.key(),
    });





    return Ok(());
}