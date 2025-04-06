use anyhow::{anyhow, Result};
use solana_client::rpc_client::RpcClient;
use solana_sdk::commitment_config::CommitmentConfig;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};
use std::str::FromStr;

pub struct SolanaClient {
    pub rpc_client: RpcClient,
    pub keypair: Keypair,
}

impl SolanaClient {
    pub fn new(rpc_url: &str, private_key: &str) -> Result<Self> {
        // Create RPC client with confirmed commitment
        let rpc_client = RpcClient::new_with_commitment(
            rpc_url.to_string(),
            CommitmentConfig::confirmed(),
        );

        // Convert private key to keypair
        let keypair = parse_keypair(private_key)?;

        Ok(Self {
            rpc_client,
            keypair,
        })
    }

    pub fn get_sol_balance(&self) -> Result<f64> {
        let balance = self
            .rpc_client
            .get_balance(&self.keypair.pubkey())?;
        
        // Convert lamports to SOL
        let sol_balance = balance as f64 / 1_000_000_000.0;
        Ok(sol_balance)
    }

    pub fn get_token_balance(&self, token_mint: &str) -> Result<u64> {
        let token_mint_pubkey = Pubkey::from_str(token_mint)?;
        let token_account = spl_associated_token_account::get_associated_token_address(
            &self.keypair.pubkey(),
            &token_mint_pubkey,
        );

        match self.rpc_client.get_token_account_balance(&token_account) {
            Ok(balance) => Ok(balance.ui_amount_to_amount(balance.ui_amount.unwrap_or(0.0), balance.decimals)),
            Err(_) => Ok(0), // Return 0 if token account doesn't exist
        }
    }
}

fn parse_keypair(private_key: &str) -> Result<Keypair> {
    let bytes = match bs58::decode(private_key).into_vec() {
        Ok(bytes) => bytes,
        Err(_) => return Err(anyhow!("Invalid private key format")),
    };

    match Keypair::from_bytes(&bytes) {
        Ok(keypair) => Ok(keypair),
        Err(_) => Err(anyhow!("Failed to construct keypair from private key")),
    }
}