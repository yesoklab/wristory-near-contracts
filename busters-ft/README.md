# Cyber Ghostbuster (`BUSTERS`) — NEAR Protocol Utility Smart Contract (`v2`)

**Contract Account (Mainnet):** `busters2.wristory.near`  
**Deploy & Init Tx:** [`EPiPwTeQGwnYXdNHSj9rT9r9EPvRvMmCQ6dY4ZNXZ3F6`](https://explorer.near.org/transactions/EPiPwTeQGwnYXdNHSj9rT9r9EPvRvMmCQ6dY4ZNXZ3F6)  
**Standard Compliance:** `NEP-141` (Fungible Token) · `NEP-145` (Storage Management) · `NEP-148` (Token Metadata)  
**Author / Project:** YesOkLab | WRISTORY Project (`wristory.near`)

---

## Overview: Why `BUSTERS v2`?

Unlike boilerplate NEP-141 tokens that only support basic transfers (`ft_transfer`), **`BUSTERS v2` (`busters2.wristory.near`)** embeds native on-chain security utility designed for the **NEAR User-Owned AI Agent Security Architecture**:

1. **Fixed Hard-Cap Supply (Zero Post-Mint Inflation):**
   - `1,000,000,000 BUSTERS` (`18` decimals) minted once at genesis (`new()`).
   - **No hidden `mint` function** exists anywhere in the contract—supply can only stay flat or decrease through verifiable burns.
2. **AI Agent Security Shield Staking (`stake_agent_shield` / `unstake_agent_shield`):**
   - Operators or sponsors lock `BUSTERS` into the contract vault against any AI Agent account (`agent_id`) to activate tiered on-chain security clearance:
     - **Tier 1 (`1,000+ BUSTERS`)**: `TIER_1_SESSION_GUARD` (Scoped Access Key Guardrail)
     - **Tier 2 (`10,000+ BUSTERS`)**: `TIER_2_TEE_ATTESTED` (Hardware TEE Confidential Enclave)
     - **Tier 3 (`100,000+ BUSTERS`)**: `TIER_3_MPC_SOVEREIGN` (MPC Chain Signatures Sovereign Execution)
3. **Deflationary Proof-of-Burn Security Audits (`burn_for_security_audit` / `burn`):**
   - Permanently burns `BUSTERS` (`FtBurn` NEP-297 event emitted) to certify on-chain AI Agent security audits (`total_audits` & `total_burned` tracked transparently).
4. **White-Hat Bounty Pool & Rogue-Agent Slashing (`fund_bounty_pool` · `reward_ghostbuster` · `slash_rogue_agent`):**
   - Security contributors can fund the on-chain bounty vault.
   - If a staked AI agent violates its policy, the guardian can execute `slash_rogue_agent`: **50% of the slashed stake is permanently burned** (deflationary penalty) and **50% is awarded directly to the threat hunter (`hunter_id`)**.
5. **Uncensorable Core Transfers (`ft_transfer` Always Open):**
   - Optional emergency pausing (`set_utility_paused`) applies **only** to staking/audit/bounty utilities—standard NEP-141 transfers remain open for wallets (Meteor Wallet) and DEX liquidity (RHEA Finance).

---

## Key Smart Contract Methods

### Read-Only Views (No Gas)
- `ft_metadata()` — Returns NEP-148 token metadata (`spec`, `name`, `symbol`, `icon`, `decimals`).
- `ft_total_supply()` — Current circulating + staked supply (`1e27 - total_burned`).
- `ft_balance_of(account_id)` — Token balance of an account.
- `get_busters_stats()` — Returns `{ total_supply, total_staked, total_burned, bounty_pool, total_audits, utility_paused, owner_id, guardian_id }`.
- `get_agent_shield(agent_id)` — Returns `{ agent_id, staked_amount, security_tier, tier_label, sponsor_id }`.

### State-Changing Utilities (`1 yoctoNEAR` Attached for Security)
- `stake_agent_shield(agent_id, amount)` — Lock `BUSTERS` to protect an AI Agent.
- `unstake_agent_shield(agent_id, amount)` — Unlock staked `BUSTERS` back to sponsor.
- `burn(amount, memo)` — Permanently burn `BUSTERS`.
- `burn_for_security_audit(agent_id, amount, audit_tag)` — Burn `BUSTERS` & record an audit on-chain.
- `fund_bounty_pool(amount)` — Deposit `BUSTERS` into the Cyber Ghostbuster bounty vault.
- `reward_ghostbuster(hunter_id, amount, report_id)` — *(Guardian)* Reward a white-hat hunter.
- `slash_rogue_agent(agent_id, slash_amount, hunter_id, evidence_hash)` — *(Guardian)* 50% burn + 50% hunter payout.
- `update_metadata(icon, reference, reference_hash)` — *(Owner)* Update NEP-148 token icon & off-chain reference.

---

## Build & Verify (NEAR VM Compatible)

Built with `near-sdk 5.30.2` and `near-contract-standards 5.30.1` using `.cargo/config.toml` (`-C target-feature=-bulk-memory`) for full NEAR VM compatibility:

```bash
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
```
