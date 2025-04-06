use anyhow::Result;
use solana_sdk::instruction::Instruction;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};
use solana_sdk::transaction::Transaction;
use solana_client::rpc_client::RpcClient;
use std::str::FromStr;

use super::client::SolanaClient;

pub struct TokenInfo {
    pub token_mint: Pubkey,
    pub token_account: Pubkey,
    pub decimals: u8,
}

impl SolanaClient {
    pub fn get_or_create_token_account(&self, token_mint: &str) -> Result<Pubkey> {
        let token_mint_pubkey = Pubkey::from_str(token_mint)?;
        let associated_token_address = spl_associated_token_account::get_associated_token_address(
            &self.keypair.pubkey(),
            &token_mint_pubkey,
        );

        // Check if account already exists
        match self.rpc_client.get_account(&associated_token_address) {
            Ok(_) => return Ok(associated_token_address),
            Err(_) => {
                // Account doesn't exist, create it
                let create_ata_ix = spl_associated_token_account::instruction::create_associated_token_account(
                    &self.keypair.pubkey(),
                    &self.keypair.pubkey(),
                    &token_mint_pubkey,
                    &spl_token::id(),
                );

                self.send_transaction(&[create_ata_ix])?;
                Ok(associated_token_address)
            }
        }
    }

    pub fn send_transaction(&self, instructions: &[Instruction]) -> Result<String> {
        let recent_blockhash = self.rpc_client.get_latest_blockhash()?;
        
        let transaction = Transaction::new_signed_with_payer(
            instructions,
            Some(&self.keypair.pubkey()),
            &[&self.keypair],
            recent_blockhash,
        );

        let signature = self.rpc_client.send_and_confirm_transaction(&transaction)?;
        Ok(signature.to_string())
    }

    pub fn get_token_info(&self, token_mint: &str) -> Result<TokenInfo> {
        let token_mint_pubkey = Pubkey::from_str(token_mint)?;
        let token_account = spl_associated_token_account::get_associated_token_address(
            &self.keypair.pubkey(),
            &token_mint_pubkey,
        );

        // Get token metadata including decimals
        let mint_account = self.rpc_client.get_account(&token_mint_pubkey)?;
        let mint = spl_token::state::Mint::unpack(&mint_account.data)?;

        Ok(TokenInfo {
            token_mint: token_mint_pubkey,
            token_account,
            decimals: mint.decimals,
        })
    }
}