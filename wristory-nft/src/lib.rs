use near_contract_standards::non_fungible_token::approval::NonFungibleTokenApproval;
use near_contract_standards::non_fungible_token::core::{
    NonFungibleTokenCore, NonFungibleTokenResolver,
};
use near_contract_standards::non_fungible_token::enumeration::NonFungibleTokenEnumeration;
use near_contract_standards::non_fungible_token::metadata::{
    NFTContractMetadata, NonFungibleTokenMetadataProvider, TokenMetadata, NFT_METADATA_SPEC,
};
use near_contract_standards::non_fungible_token::{NonFungibleToken, Token, TokenId};
use near_sdk::borsh::BorshSerialize;
use near_sdk::json_types::{Base64VecU8, U128};
use near_sdk::store::LookupMap;
use near_sdk::{
    assert_one_yocto, env, log, near, require, AccountId, BorshStorageKey, NearToken,
    PanicOnDefault, Promise, PromiseOrValue,
};
use std::collections::HashMap;

const MAX_ROYALTY_BPS: u32 = 5_000; // 50% cap (10,000 bps = 100%)
const BPS_DENOMINATOR: u128 = 10_000;

#[derive(BorshSerialize, BorshStorageKey)]
#[borsh(crate = "near_sdk::borsh")]
pub enum StorageKey {
    NonFungibleToken,
    TokenMetadata,
    Enumeration,
    Approval,
    TokenRoyalties,
    TokenSeeds,
}

#[near(serializers = [json])]
pub struct Payout {
    pub payout: HashMap<AccountId, U128>,
}

#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct WristoryGenerativeNftContract {
    tokens: NonFungibleToken,
    metadata: NFTContractMetadata,
    default_royalty_bps: u32,
    royalties_by_id: LookupMap<TokenId, HashMap<AccountId, u32>>,
    seeds_by_id: LookupMap<TokenId, String>,
}

#[near]
impl WristoryGenerativeNftContract {
    #[init]
    pub fn new(
        owner_id: AccountId,
        metadata: NFTContractMetadata,
        default_royalty_bps: Option<u32>,
    ) -> Self {
        require!(!env::state_exists(), "Already initialized");
        metadata.assert_valid();
        require!(
            metadata.spec == NFT_METADATA_SPEC,
            "Invalid NFT metadata spec"
        );
        let royalty_bps = default_royalty_bps.unwrap_or(500);
        require!(
            royalty_bps <= MAX_ROYALTY_BPS,
            "Default royalty cannot exceed 5000 bps (50%)"
        );

        let contract_id = env::current_account_id();
        log!(
            "WRISTORY_NFT_INIT owner={} royalty_bps={} contract={}",
            owner_id,
            royalty_bps,
            contract_id
        );

        Self {
            tokens: NonFungibleToken::new(
                StorageKey::NonFungibleToken,
                owner_id,
                Some(StorageKey::TokenMetadata),
                Some(StorageKey::Enumeration),
                Some(StorageKey::Approval),
            ),
            metadata,
            default_royalty_bps: royalty_bps,
            royalties_by_id: LookupMap::new(StorageKey::TokenRoyalties),
            seeds_by_id: LookupMap::new(StorageKey::TokenSeeds),
        }
    }

    /// Mint a WRISTORY Generative 3D NFT (media GIF + animation_url HTML + on-chain seed).
    /// Measures exact storage delta and refunds excess attached NEAR automatically.
    #[payable]
    pub fn nft_mint(
        &mut self,
        token_id: TokenId,
        receiver_id: AccountId,
        token_metadata: TokenMetadata,
        perpetual_royalties: Option<HashMap<AccountId, u32>>,
    ) -> Token {
        require!(
            env::predecessor_account_id() == self.tokens.owner_id,
            "Only collection owner can mint"
        );
        require!(!token_id.trim().is_empty(), "token_id cannot be empty");

        let initial_storage = env::storage_usage();

        // Derive deterministic 256-bit generative seed on-chain for this token
        let mut entropy = Vec::new();
        entropy.extend_from_slice(token_id.as_bytes());
        entropy.extend_from_slice(&env::block_height().to_le_bytes());
        entropy.extend_from_slice(&env::block_timestamp().to_le_bytes());
        entropy.extend_from_slice(&env::random_seed());
        let digest = env::sha256(&entropy);
        let seed_hex = format!("0x{}", hex_encode(&digest));
        self.seeds_by_id.insert(token_id.clone(), seed_hex.clone());

        if let Some(royalties) = perpetual_royalties {
            require!(
                royalties.len() <= 10,
                "Maximum 10 royalty recipients per token"
            );
            let total_bps: u32 = royalties.values().copied().sum();
            require!(
                total_bps <= MAX_ROYALTY_BPS,
                "Total royalties cannot exceed 5000 bps (50%)"
            );
            if !royalties.is_empty() {
                self.royalties_by_id.insert(token_id.clone(), royalties);
            }
        }

        let token = self
            .tokens
            .internal_mint(token_id.clone(), receiver_id.clone(), Some(token_metadata));

        let storage_used = env::storage_usage().saturating_sub(initial_storage);
        let required_cost = env::storage_byte_cost().saturating_mul(storage_used as u128);
        let attached = env::attached_deposit();
        require!(
            attached >= required_cost,
            format!(
                "Must attach at least {} yoctoNEAR to cover storage ({} bytes)",
                required_cost.as_yoctonear(),
                storage_used
            )
        );

        let refund = attached.saturating_sub(required_cost);
        if refund.as_yoctonear() > 1 {
            Promise::new(env::predecessor_account_id()).transfer(refund);
        }

        log!(
            "WRISTORY_NFT_MINTED token_id={} receiver={} seed={}",
            token_id,
            receiver_id,
            seed_hex
        );
        token
    }

    /// Update collection-level NEP-177 metadata (icon, base_uri, reference) without migration.
    #[payable]
    pub fn update_contract_metadata(
        &mut self,
        icon: Option<String>,
        base_uri: Option<String>,
        reference: Option<String>,
        reference_hash: Option<Base64VecU8>,
    ) {
        assert_one_yocto();
        require!(
            env::predecessor_account_id() == self.tokens.owner_id,
            "Only collection owner can update contract metadata"
        );
        if let Some(v) = icon {
            self.metadata.icon = Some(v);
        }
        if let Some(v) = base_uri {
            self.metadata.base_uri = Some(v);
        }
        if let Some(v) = reference {
            self.metadata.reference = Some(v);
        }
        if let Some(v) = reference_hash {
            self.metadata.reference_hash = Some(v);
        }
        self.metadata.assert_valid();
        log!("NFT_CONTRACT_METADATA_UPDATED");
    }

    /// Read the on-chain deterministic 256-bit generative seed assigned to a token.
    pub fn get_token_seed(&self, token_id: TokenId) -> Option<String> {
        self.seeds_by_id.get(&token_id).cloned()
    }

    // =========================================================================
    // NEP-199 Royalties & Payouts
    // =========================================================================

    pub fn nft_payout(
        &self,
        token_id: TokenId,
        balance: U128,
        max_len_payout: Option<u32>,
    ) -> Payout {
        let token = self
            .tokens
            .nft_token(token_id.clone())
            .expect("Token not found");
        self.compute_payout(&token_id, &token.owner_id, balance.into(), max_len_payout)
    }

    #[payable]
    pub fn nft_transfer_payout(
        &mut self,
        receiver_id: AccountId,
        token_id: TokenId,
        approval_id: Option<u64>,
        memo: Option<String>,
        balance: U128,
        max_len_payout: Option<u32>,
    ) -> Payout {
        assert_one_yocto();
        let token = self
            .tokens
            .nft_token(token_id.clone())
            .expect("Token not found");
        let payout =
            self.compute_payout(&token_id, &token.owner_id, balance.into(), max_len_payout);
        self.tokens
            .nft_transfer(receiver_id, token_id, approval_id, memo);
        payout
    }

    fn compute_payout(
        &self,
        token_id: &TokenId,
        owner_id: &AccountId,
        balance: u128,
        max_len_payout: Option<u32>,
    ) -> Payout {
        let max_len = max_len_payout.unwrap_or(10) as usize;
        let mut payout_map: HashMap<AccountId, U128> = HashMap::new();
        let mut total_royalty_amount: u128 = 0;

        if let Some(token_royalties) = self.royalties_by_id.get(token_id) {
            for (recipient, bps) in token_royalties.iter() {
                if recipient != owner_id && *bps > 0 {
                    let amount = (balance * (*bps as u128)) / BPS_DENOMINATOR;
                    total_royalty_amount += amount;
                    let entry = payout_map.entry(recipient.clone()).or_insert(U128(0));
                    entry.0 += amount;
                }
            }
        } else if self.default_royalty_bps > 0 && &self.tokens.owner_id != owner_id {
            let amount = (balance * (self.default_royalty_bps as u128)) / BPS_DENOMINATOR;
            total_royalty_amount += amount;
            payout_map.insert(self.tokens.owner_id.clone(), U128(amount));
        }

        let seller_amount = balance.saturating_sub(total_royalty_amount);
        let seller_entry = payout_map.entry(owner_id.clone()).or_insert(U128(0));
        seller_entry.0 += seller_amount;

        require!(
            payout_map.len() <= max_len,
            "Payout recipients exceed max_len_payout"
        );
        Payout { payout: payout_map }
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

#[near]
impl NonFungibleTokenCore for WristoryGenerativeNftContract {
    #[payable]
    fn nft_transfer(
        &mut self,
        receiver_id: AccountId,
        token_id: TokenId,
        approval_id: Option<u64>,
        memo: Option<String>,
    ) {
        self.tokens
            .nft_transfer(receiver_id, token_id, approval_id, memo);
    }

    #[payable]
    fn nft_transfer_call(
        &mut self,
        receiver_id: AccountId,
        token_id: TokenId,
        approval_id: Option<u64>,
        memo: Option<String>,
        msg: String,
    ) -> PromiseOrValue<bool> {
        self.tokens
            .nft_transfer_call(receiver_id, token_id, approval_id, memo, msg)
    }

    fn nft_token(&self, token_id: TokenId) -> Option<Token> {
        self.tokens.nft_token(token_id)
    }
}

#[near]
impl NonFungibleTokenResolver for WristoryGenerativeNftContract {
    #[private]
    fn nft_resolve_transfer(
        &mut self,
        previous_owner_id: AccountId,
        receiver_id: AccountId,
        token_id: TokenId,
        approved_account_ids: Option<HashMap<AccountId, u64>>,
    ) -> bool {
        self.tokens.nft_resolve_transfer(
            previous_owner_id,
            receiver_id,
            token_id,
            approved_account_ids,
        )
    }
}

#[near]
impl NonFungibleTokenApproval for WristoryGenerativeNftContract {
    #[payable]
    fn nft_approve(
        &mut self,
        token_id: TokenId,
        account_id: AccountId,
        msg: Option<String>,
    ) -> Option<Promise> {
        self.tokens.nft_approve(token_id, account_id, msg)
    }

    #[payable]
    fn nft_revoke(&mut self, token_id: TokenId, account_id: AccountId) {
        self.tokens.nft_revoke(token_id, account_id);
    }

    #[payable]
    fn nft_revoke_all(&mut self, token_id: TokenId) {
        self.tokens.nft_revoke_all(token_id);
    }

    fn nft_is_approved(
        &self,
        token_id: TokenId,
        approved_account_id: AccountId,
        approval_id: Option<u64>,
    ) -> bool {
        self.tokens
            .nft_is_approved(token_id, approved_account_id, approval_id)
    }
}

#[near]
impl NonFungibleTokenEnumeration for WristoryGenerativeNftContract {
    fn nft_total_supply(&self) -> U128 {
        self.tokens.nft_total_supply()
    }

    fn nft_tokens(&self, from_index: Option<U128>, limit: Option<u64>) -> Vec<Token> {
        self.tokens.nft_tokens(from_index, limit)
    }

    fn nft_supply_for_owner(&self, account_id: AccountId) -> U128 {
        self.tokens.nft_supply_for_owner(account_id)
    }

    fn nft_tokens_for_owner(
        &self,
        account_id: AccountId,
        from_index: Option<U128>,
        limit: Option<u64>,
    ) -> Vec<Token> {
        self.tokens
            .nft_tokens_for_owner(account_id, from_index, limit)
    }
}

#[near]
impl NonFungibleTokenMetadataProvider for WristoryGenerativeNftContract {
    fn nft_metadata(&self) -> NFTContractMetadata {
        self.metadata.clone()
    }
}
