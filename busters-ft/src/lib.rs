use near_contract_standards::fungible_token::events::FtBurn;
use near_contract_standards::fungible_token::metadata::{
    FungibleTokenMetadata, FungibleTokenMetadataProvider, FT_METADATA_SPEC,
};
use near_contract_standards::fungible_token::{
    FungibleToken, FungibleTokenCore, FungibleTokenResolver,
};
use near_contract_standards::storage_management::{
    StorageBalance, StorageBalanceBounds, StorageManagement,
};
use near_sdk::borsh::BorshSerialize;
use near_sdk::json_types::{Base64VecU8, U128};
use near_sdk::store::LookupMap;
use near_sdk::{
    assert_one_yocto, env, log, near, require, AccountId, BorshStorageKey, NearToken,
    PanicOnDefault, PromiseOrValue,
};

/// 1 BUSTERS = 10^18 base units (18 decimals)
const ONE_BUSTERS: u128 = 1_000_000_000_000_000_000;
const TIER_1_MIN_STAKE: u128 = 1_000 * ONE_BUSTERS;
const TIER_2_MIN_STAKE: u128 = 10_000 * ONE_BUSTERS;
const TIER_3_MIN_STAKE: u128 = 100_000 * ONE_BUSTERS;

#[derive(BorshSerialize, BorshStorageKey)]
#[borsh(crate = "near_sdk::borsh")]
pub enum StorageKey {
    FungibleToken,
    ShieldStakes,
    ShieldSponsors,
}

#[near(serializers = [json])]
pub struct BustersStatsView {
    pub total_supply: U128,
    pub total_staked: U128,
    pub total_burned: U128,
    pub bounty_pool: U128,
    pub total_audits: u64,
    pub utility_paused: bool,
    pub owner_id: AccountId,
    pub guardian_id: AccountId,
}

#[near(serializers = [json])]
pub struct AgentShieldView {
    pub agent_id: AccountId,
    pub staked_amount: U128,
    pub security_tier: u8,
    pub tier_label: String,
    pub sponsor_id: Option<AccountId>,
}

#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct CyberGhostbusterContract {
    token: FungibleToken,
    metadata: FungibleTokenMetadata,
    owner_id: AccountId,
    guardian_id: AccountId,
    shield_stakes: LookupMap<AccountId, u128>,
    shield_sponsors: LookupMap<AccountId, AccountId>,
    total_staked: u128,
    total_burned: u128,
    bounty_pool: u128,
    total_audits: u64,
    utility_paused: bool,
}

#[near]
impl CyberGhostbusterContract {
    /// Initialize Cyber Ghostbuster (BUSTERS) with fixed hard-cap supply (no post-mint inflation).
    #[init]
    pub fn new(
        owner_id: AccountId,
        total_supply: U128,
        metadata: FungibleTokenMetadata,
    ) -> Self {
        require!(!env::state_exists(), "Already initialized");
        metadata.assert_valid();
        require!(
            metadata.spec == FT_METADATA_SPEC,
            "Invalid FT metadata spec"
        );

        let mut this = Self {
            token: FungibleToken::new(StorageKey::FungibleToken),
            metadata,
            owner_id: owner_id.clone(),
            guardian_id: owner_id.clone(),
            shield_stakes: LookupMap::new(StorageKey::ShieldStakes),
            shield_sponsors: LookupMap::new(StorageKey::ShieldSponsors),
            total_staked: 0,
            total_burned: 0,
            bounty_pool: 0,
            total_audits: 0,
            utility_paused: false,
        };

        let contract_id = env::current_account_id();
        this.token.internal_register_account(&contract_id);
        if owner_id != contract_id {
            this.token.internal_register_account(&owner_id);
        }
        this.token.internal_deposit(&owner_id, total_supply.into());

        log!(
            "BUSTERS_INIT owner={} supply={} contract={}",
            owner_id,
            total_supply.0,
            contract_id
        );
        this
    }

    // =========================================================================
    // 1. AI Agent Security Shield Staking (Token Lock-Up & Utility Demand)
    // =========================================================================

    /// Stake BUSTERS to protect an AI Agent account and unlock TEE/MPC Security Tiers.
    #[payable]
    pub fn stake_agent_shield(&mut self, agent_id: AccountId, amount: U128) -> AgentShieldView {
        assert_one_yocto();
        require!(!self.utility_paused, "Utility operations are currently paused");
        let raw_amount: u128 = amount.into();
        require!(raw_amount > 0, "Stake amount must be positive");

        let caller = env::predecessor_account_id();
        let vault = env::current_account_id();

        if let Some(existing_sponsor) = self.shield_sponsors.get(&agent_id) {
            require!(
                existing_sponsor == &caller,
                "Only the active shield sponsor can add stake for this agent"
            );
        } else {
            self.shield_sponsors.insert(agent_id.clone(), caller.clone());
        }

        self.token.internal_transfer(
            &caller,
            &vault,
            raw_amount,
            Some(format!("BUSTERS Shield Stake for {}", agent_id)),
        );

        let prev = *self.shield_stakes.get(&agent_id).unwrap_or(&0);
        let next = prev.checked_add(raw_amount).expect("Stake overflow");
        self.shield_stakes.insert(agent_id.clone(), next);
        self.total_staked = self
            .total_staked
            .checked_add(raw_amount)
            .expect("Total stake overflow");

        log!(
            "SHIELD_STAKED sponsor={} agent={} added={} total_agent_stake={}",
            caller,
            agent_id,
            raw_amount,
            next
        );
        self.get_agent_shield(agent_id)
    }

    /// Unstake BUSTERS from an AI Agent shield back to the original sponsor.
    #[payable]
    pub fn unstake_agent_shield(&mut self, agent_id: AccountId, amount: U128) -> AgentShieldView {
        assert_one_yocto();
        require!(!self.utility_paused, "Utility operations are currently paused");
        let raw_amount: u128 = amount.into();
        require!(raw_amount > 0, "Unstake amount must be positive");

        let caller = env::predecessor_account_id();
        let sponsor = self
            .shield_sponsors
            .get(&agent_id)
            .expect("No active shield for this agent");
        require!(sponsor == &caller, "Only the shield sponsor can unstake");

        let current_stake = *self.shield_stakes.get(&agent_id).unwrap_or(&0);
        require!(current_stake >= raw_amount, "Insufficient agent stake");

        let vault = env::current_account_id();
        self.token.internal_transfer(
            &vault,
            &caller,
            raw_amount,
            Some(format!("BUSTERS Shield Unstake from {}", agent_id)),
        );

        let remaining = current_stake - raw_amount;
        if remaining == 0 {
            self.shield_stakes.remove(&agent_id);
            self.shield_sponsors.remove(&agent_id);
        } else {
            self.shield_stakes.insert(agent_id.clone(), remaining);
        }
        self.total_staked -= raw_amount;

        log!(
            "SHIELD_UNSTAKED sponsor={} agent={} removed={} remaining={}",
            caller,
            agent_id,
            raw_amount,
            remaining
        );
        self.get_agent_shield(agent_id)
    }

    // =========================================================================
    // 2. Deflationary Proof-of-Burn & AI Security Audit Credits
    // =========================================================================

    /// Permanently burn BUSTERS from caller's balance to reduce total supply.
    #[payable]
    pub fn burn(&mut self, amount: U128, memo: Option<String>) {
        assert_one_yocto();
        let raw_amount: u128 = amount.into();
        require!(raw_amount > 0, "Burn amount must be positive");

        let caller = env::predecessor_account_id();
        self.token.internal_withdraw(&caller, raw_amount);
        self.total_burned = self
            .total_burned
            .checked_add(raw_amount)
            .expect("Burn counter overflow");

        FtBurn {
            owner_id: &caller,
            amount,
            memo: memo.as_deref(),
        }
        .emit();
    }

    /// Burn BUSTERS to record an on-chain AI Agent Security / TEE Attestation Audit.
    #[payable]
    pub fn burn_for_security_audit(
        &mut self,
        agent_id: AccountId,
        amount: U128,
        audit_tag: String,
    ) -> u64 {
        assert_one_yocto();
        require!(!self.utility_paused, "Utility operations are currently paused");
        let raw_amount: u128 = amount.into();
        require!(raw_amount > 0, "Audit burn amount must be positive");
        require!(!audit_tag.trim().is_empty(), "audit_tag cannot be empty");

        let caller = env::predecessor_account_id();
        let memo_str = format!("SECURITY_AUDIT:{}:{}", agent_id, audit_tag);

        self.token.internal_withdraw(&caller, raw_amount);
        self.total_burned = self
            .total_burned
            .checked_add(raw_amount)
            .expect("Burn counter overflow");
        self.total_audits += 1;

        FtBurn {
            owner_id: &caller,
            amount,
            memo: Some(&memo_str),
        }
        .emit();

        log!(
            "SECURITY_AUDIT_BURNED auditor={} agent={} amount={} audit_id={} tag={}",
            caller,
            agent_id,
            raw_amount,
            self.total_audits,
            audit_tag
        );
        self.total_audits
    }

    // =========================================================================
    // 3. Cyber Ghostbuster Bounty Pool & Rogue-Agent Slashing
    // =========================================================================

    /// Fund the on-chain Cyber Ghostbuster security bounty pool.
    #[payable]
    pub fn fund_bounty_pool(&mut self, amount: U128) -> U128 {
        assert_one_yocto();
        require!(!self.utility_paused, "Utility operations are currently paused");
        let raw_amount: u128 = amount.into();
        require!(raw_amount > 0, "Funding amount must be positive");

        let caller = env::predecessor_account_id();
        let vault = env::current_account_id();
        self.token.internal_transfer(
            &caller,
            &vault,
            raw_amount,
            Some("Fund Cyber Ghostbuster Bounty Pool".to_string()),
        );
        self.bounty_pool = self
            .bounty_pool
            .checked_add(raw_amount)
            .expect("Bounty pool overflow");
        U128(self.bounty_pool)
    }

    /// Guardian rewards a verified threat hunter from the Bounty Pool.
    /// Note: hunter_id must have already registered via storage_deposit.
    #[payable]
    pub fn reward_ghostbuster(
        &mut self,
        hunter_id: AccountId,
        amount: U128,
        report_id: String,
    ) {
        assert_one_yocto();
        self.assert_guardian();
        let raw_amount: u128 = amount.into();
        require!(raw_amount > 0 && raw_amount <= self.bounty_pool, "Invalid bounty amount");
        require!(
            self.token.storage_balance_of(hunter_id.clone()).is_some(),
            "Hunter must call storage_deposit first"
        );

        let vault = env::current_account_id();
        self.bounty_pool -= raw_amount;
        self.token.internal_transfer(
            &vault,
            &hunter_id,
            raw_amount,
            Some(format!("GHOSTBUSTER_BOUNTY:{}", report_id)),
        );
    }

    /// Slash a malicious/rogue staked AI Agent: 50% burned forever, 50% awarded to hunter.
    #[payable]
    pub fn slash_rogue_agent(
        &mut self,
        agent_id: AccountId,
        slash_amount: U128,
        hunter_id: AccountId,
        evidence_hash: String,
    ) {
        assert_one_yocto();
        self.assert_guardian();
        let raw_slash: u128 = slash_amount.into();
        require!(raw_slash > 0, "Slash amount must be positive");
        require!(
            self.token.storage_balance_of(hunter_id.clone()).is_some(),
            "Hunter must call storage_deposit first"
        );

        let staked = *self.shield_stakes.get(&agent_id).unwrap_or(&0);
        require!(staked >= raw_slash, "Slash exceeds agent stake");

        let remaining = staked - raw_slash;
        if remaining == 0 {
            self.shield_stakes.remove(&agent_id);
            self.shield_sponsors.remove(&agent_id);
        } else {
            self.shield_stakes.insert(agent_id.clone(), remaining);
        }
        self.total_staked -= raw_slash;

        let burn_part = raw_slash / 2;
        let hunter_part = raw_slash - burn_part;
        let vault = env::current_account_id();

        if burn_part > 0 {
            let slash_memo = format!("ROGUE_AGENT_SLASH:{}", agent_id);
            self.token.internal_withdraw(&vault, burn_part);
            self.total_burned = self
                .total_burned
                .checked_add(burn_part)
                .expect("Burn overflow");
            FtBurn {
                owner_id: &vault,
                amount: U128(burn_part),
                memo: Some(&slash_memo),
            }
            .emit();
        }

        if hunter_part > 0 {
            self.token.internal_transfer(
                &vault,
                &hunter_id,
                hunter_part,
                Some(format!("ROGUE_AGENT_BOUNTY:{}:{}", agent_id, evidence_hash)),
            );
        }

        log!(
            "ROGUE_AGENT_SLASHED agent={} burned={} rewarded_hunter={} hunter={} evidence={}",
            agent_id,
            burn_part,
            hunter_part,
            hunter_id,
            evidence_hash
        );
    }

    // =========================================================================
    // 4. Governance & View Methods
    // =========================================================================

    #[payable]
    pub fn set_guardian(&mut self, new_guardian_id: AccountId) {
        assert_one_yocto();
        require!(
            env::predecessor_account_id() == self.owner_id,
            "Only owner can update guardian"
        );
        self.guardian_id = new_guardian_id;
    }

    #[payable]
    pub fn set_utility_paused(&mut self, paused: bool) {
        assert_one_yocto();
        self.assert_guardian();
        self.utility_paused = paused;
    }

    /// Update on-chain NEP-148 token icon (Data URL) and optional off-chain metadata reference.
    #[payable]
    pub fn update_metadata(
        &mut self,
        icon: Option<String>,
        reference: Option<String>,
        reference_hash: Option<Base64VecU8>,
    ) {
        assert_one_yocto();
        require!(
            env::predecessor_account_id() == self.owner_id,
            "Only owner can update metadata"
        );
        if let Some(new_icon) = icon {
            self.metadata.icon = Some(new_icon);
        }
        if let Some(new_ref) = reference {
            self.metadata.reference = Some(new_ref);
        }
        if let Some(new_hash) = reference_hash {
            self.metadata.reference_hash = Some(new_hash);
        }
        self.metadata.assert_valid();
        log!("METADATA_UPDATED contract={}", env::current_account_id());
    }

    pub fn get_busters_stats(&self) -> BustersStatsView {
        BustersStatsView {
            total_supply: self.token.ft_total_supply(),
            total_staked: U128(self.total_staked),
            total_burned: U128(self.total_burned),
            bounty_pool: U128(self.bounty_pool),
            total_audits: self.total_audits,
            utility_paused: self.utility_paused,
            owner_id: self.owner_id.clone(),
            guardian_id: self.guardian_id.clone(),
        }
    }

    pub fn get_agent_shield(&self, agent_id: AccountId) -> AgentShieldView {
        let staked = *self.shield_stakes.get(&agent_id).unwrap_or(&0);
        let (security_tier, tier_label) = if staked >= TIER_3_MIN_STAKE {
            (3, "TIER_3_MPC_SOVEREIGN".to_string())
        } else if staked >= TIER_2_MIN_STAKE {
            (2, "TIER_2_TEE_ATTESTED".to_string())
        } else if staked >= TIER_1_MIN_STAKE {
            (1, "TIER_1_SESSION_GUARD".to_string())
        } else {
            (0, "UNPROTECTED".to_string())
        };

        AgentShieldView {
            agent_id: agent_id.clone(),
            staked_amount: U128(staked),
            security_tier,
            tier_label,
            sponsor_id: self.shield_sponsors.get(&agent_id).cloned(),
        }
    }

    fn assert_guardian(&self) {
        let caller = env::predecessor_account_id();
        require!(
            caller == self.owner_id || caller == self.guardian_id,
            "Caller is not owner or security guardian"
        );
    }
}

#[near]
impl FungibleTokenCore for CyberGhostbusterContract {
    #[payable]
    fn ft_transfer(&mut self, receiver_id: AccountId, amount: U128, memo: Option<String>) {
        self.token.ft_transfer(receiver_id, amount, memo);
    }

    #[payable]
    fn ft_transfer_call(
        &mut self,
        receiver_id: AccountId,
        amount: U128,
        memo: Option<String>,
        msg: String,
    ) -> PromiseOrValue<U128> {
        self.token.ft_transfer_call(receiver_id, amount, memo, msg)
    }

    fn ft_total_supply(&self) -> U128 {
        self.token.ft_total_supply()
    }

    fn ft_balance_of(&self, account_id: AccountId) -> U128 {
        self.token.ft_balance_of(account_id)
    }
}

#[near]
impl FungibleTokenResolver for CyberGhostbusterContract {
    #[private]
    fn ft_resolve_transfer(
        &mut self,
        sender_id: AccountId,
        receiver_id: AccountId,
        amount: U128,
    ) -> U128 {
        self.token.ft_resolve_transfer(sender_id, receiver_id, amount)
    }
}

#[near]
impl StorageManagement for CyberGhostbusterContract {
    #[payable]
    fn storage_deposit(
        &mut self,
        account_id: Option<AccountId>,
        registration_only: Option<bool>,
    ) -> StorageBalance {
        self.token.storage_deposit(account_id, registration_only)
    }

    #[payable]
    fn storage_withdraw(&mut self, amount: Option<NearToken>) -> StorageBalance {
        self.token.storage_withdraw(amount)
    }

    #[payable]
    fn storage_unregister(&mut self, force: Option<bool>) -> bool {
        #[allow(unused_variables)]
        if let Some((account_id, balance)) = self.token.internal_storage_unregister(force) {
            log!("Closed @{} with {}", account_id, balance);
            true
        } else {
            false
        }
    }

    fn storage_balance_bounds(&self) -> StorageBalanceBounds {
        self.token.storage_balance_bounds()
    }

    fn storage_balance_of(&self, account_id: AccountId) -> Option<StorageBalance> {
        self.token.storage_balance_of(account_id)
    }
}

#[near]
impl FungibleTokenMetadataProvider for CyberGhostbusterContract {
    fn ft_metadata(&self) -> FungibleTokenMetadata {
        self.metadata.clone()
    }
}
