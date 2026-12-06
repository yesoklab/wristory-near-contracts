# WRISTORY — NEAR Protocol Smart Contracts

**User-Owned AI Agent Security Architecture · Official Mainnet Contracts**  
Built by **YesOkLab | WRISTORY Project** ([wristory.co.kr](https://www.wristory.co.kr)) · Mainnet Owner: `wristory.near`

---

## Deployed Mainnet Contracts

| Contract | Account ID | Standards | Purpose | Explorer |
| :--- | :--- | :--- | :--- | :--- |
| **Cyber Ghostbuster (`BUSTERS v2`)** | `busters2.wristory.near` | `NEP-141` · `NEP-145` · `NEP-148` | Fixed-supply AI Security Utility Token | [NearBlocks](https://nearblocks.io/token/busters2.wristory.near) |
| **WRISTORY 3D Security NFT** | `nft2.wristory.near` | `NEP-171` · `NEP-177` · `NEP-178` · `NEP-181` · `NEP-199` | Interactive 3D WebGL Generative Art Collection | [NearBlocks](https://nearblocks.io/address/nft2.wristory.near) |

---

## Repository Structure

* **[`busters-ft/`](./busters-ft/README.md)** — **Cyber Ghostbuster (`BUSTERS v2`)** Rust smart contract, off-chain metadata, and NEP-148 icon payload:
  * **Fixed Hard-Cap Supply (`1,000,000,000 BUSTERS`, `18` decimals):** Zero post-mint inflation; no `mint` function exists post-genesis.
  * **3-Tier AI Agent Security Shield Staking (`stake_agent_shield` / `unstake_agent_shield`):** Lock `BUSTERS` to unlock `TIER_1_SESSION_GUARD`, `TIER_2_TEE_ATTESTED`, and `TIER_3_MPC_SOVEREIGN`.
  * **Deflationary Proof-of-Burn Audits (`burn` / `burn_for_security_audit`):** Verifiable `FtBurn` events permanently reducing circulating supply.
  * **White-Hat Bounty Pool & Rogue-Agent Slashing (`fund_bounty_pool` · `reward_ghostbuster` · `slash_rogue_agent`):** 50% permanent burn + 50% reward payout to threat hunters.
* **[`wristory-nft/`](./wristory-nft/README.md)** — **WRISTORY AI Agent 3D Security Architecture** generative NFT contract & self-contained Three.js WebGL PBR artwork:
  * Stores animated GIF previews (`media`) alongside full interactive 3D HTML (`extra.animation_url`) on IPFS.
  * Generates an on-chain 256-bit deterministic generative seed per edition (`get_token_seed`) and enforces `NEP-199` perpetual royalties (`5%` default).

---

## Related Links

* **Official Portal:** [https://www.wristory.co.kr](https://www.wristory.co.kr)
* **Portal Repository:** [yesoklab/wristory-portal-v2](https://github.com/yesoklab/wristory-portal-v2)
