# HarvestFi

> On-chain PALUWAGAN rotating savings & lending pool for rice farmer
> cooperatives in Central Luzon — no rural bank, no loan shark, no paper ledger.

## Problem
A rice farmer in Nueva Ecija needs ₱12,000 for seedling inputs before the
wet season. Rural bank loans take 6 weeks and charge 24–36% annually.
The alternative is a 5-6 loan shark at 20% per cropping cycle.

## Solution
10 cooperative members each deposit a fixed USDC amount weekly. A Soroban
contract enforces the PALUWAGAN rotation — when all members have paid, the
full pool auto-disburses to the current slot-holder. No trust required.
No intermediary. Sub-cent Stellar fees make ₱50 weekly deposits viable.

## Vision
Formalize the $2B+ informal PALUWAGAN economy in the Philippines on-chain.
Every farmer who completes a cycle builds an on-chain savings reputation
(SBT) that unlocks larger lending tiers next season — a credit score for
the unbanked, earned by showing up weekly.

## Stellar Features Used
- Soroban smart contracts (PALUWAGAN state machine, auto-disbursement)
- USDC token transfers (Circle / LandBank SEP-6 anchor)
- Trustlines (members opt into cooperative pool token)
- Clawback flag (remove delinquent member, freeze slot)
- Custom HarvestToken (yield-bearing receipt for idle pool liquidity)
- Stellar DEX path payments (idle USDC earns yield between cycles)

## Hackathon Timeline
Day 1 — Soroban contract + testnet deploy + 5 tests passing
Day 2 — React mobile-first UI + GCash mock anchor integration
Day 3 — Live demo: 3-member pool full cycle on testnet in under 2 min

## Prerequisites
Rust 1.74+ with wasm32 target:
  `rustup target add wasm32-unknown-unknown`

Stellar CLI 21.x:
  `cargo install --locked stellar-cli --features opt`

## Build
```bash
stellar contract build
# → target/wasm32-unknown-unknown/release/harvest_fi.wasm
```

## Test
```bash
cargo test
# Runs all 5 unit tests; expect 5 passing, 0 failing
```

## Deploy to Testnet
```bash
stellar keys generate --global coop_admin --network testnet
stellar keys fund coop_admin --network testnet

stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/harvest_fi.wasm \
  --source coop_admin \
  --network testnet
# → returns CONTRACT_ID

stellar contract invoke \
  --id <CONTRACT_ID> \
  --source coop_admin \
  --network testnet \
  -- initialize \
  --admin <ADMIN_ADDRESS> \
  --members '["GFARMER1...", "GFARMER2...", "GFARMER3..."]' \
  --deposit_amount 5000000000 \
  --usdc_token <USDC_ADDRESS>
```

## Sample CLI — Member deposits
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source farmer1_key \
  --network testnet \
  -- deposit \
  --caller <FARMER1_ADDRESS>
# Repeat for all members; on the last deposit,
# auto-disbursement fires to the current slot holder.
```

## Sample CLI — Check pool status
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source coop_admin \
  --network testnet \
  -- pool_status
# Returns: (pool_balance_usdc, current_slot_index, total_cycles_completed)
```