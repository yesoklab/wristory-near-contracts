# WRISTORY · NEAR User-Owned AI Agent 3D Security Architecture (`NEP-171 / NEP-177 / NEP-199`)

**Collection Contract (Mainnet):** `nft.wristory.near`  
**Owner / Creator:** `wristory.near` (YesOkLab | WRISTORY Project)  
**Companion Utility Token:** `busters2.wristory.near` (`Cyber Ghostbuster · BUSTERS v2`)  
**Standards:** `NEP-171` (Core) · `NEP-177` (Metadata) · `NEP-178` (Approvals) · `NEP-181` (Enumeration) · `NEP-199` (Royalties Payout)

---

## Features
1. **Interactive 3D WebGL Generative Art Support (`animation_url` + `media`):**
   - Stores animated GIF preview in `media` and self-contained Three.js PBR HTML in `extra.animation_url` (and optional `reference` JSON).
   - Automatically generates an on-chain deterministic `generative_seed` per token using NEAR block entropy if not manually specified.
2. **Perpetual Creator Royalties (`NEP-199`):**
   - Built-in `nft_payout` and `nft_transfer_payout` supporting up to 50% (5,000 bps) total royalties (default 5% / `500 bps` to `wristory.near`).
3. **Minimal WASM Footprint:**
   - Built with `opt-level = "z"`, `lto = true`, `strip = "symbols"`, and `-C target-feature=-bulk-memory` for low NEAR storage staking deposit and full NEAR VM compatibility.

---

## Build & Deploy (Windows PowerShell)

```powershell
cargo build --target wasm32-unknown-unknown --release
Copy-Item -Force target\wasm32-unknown-unknown\release\wristory_nft.wasm wristory_nft.wasm
```
