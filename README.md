# MarketTrust EscrowID

Soroban seller identity and order escrow system with immutable reputation state and an agentic paid risk API.

## Problem

Fake online stores and counterfeit sellers can disappear across platforms because identity, reputation, and dispute evidence are siloed. Buyers and marketplaces need a verifiable seller badge and escrow-backed order proof.

## How It Works

An operator verifies seller business evidence and writes a reputation score to Soroban. Buyers open order escrow records against verified sellers. After delivery, the buyer releases the order. Dispute reviewers can flag sellers and increase dispute count without deleting prior history.

## How It Uses Stellar

- Soroban contract: `contracts/SellerIdentityEscrow`
- Stellar testnet RPC: `https://soroban-testnet.stellar.org`
- Asset plan: escrow settlement through PHPC or USDC Stellar Asset Contracts
- Agentic payments: x402-style paid seller risk API
- Contract functions: `verify_seller`, `open_order`, `release_order`, `flag_seller`, `get_seller`, `get_order`
- Standards: SEP-0010, SEP-0041, SEP-0048, x402, SAC

## Track

Track 4 AI-Powered Stellar Apps

## Tech Stack

- Framework: Next.js App Router
- Language: TypeScript, Rust
- Stellar SDK: `@stellar/stellar-sdk`
- Contract SDK: `soroban-sdk`
- Network: Stellar testnet

## Setup & Run

```powershell
npm install
npm run dev
```

## Build

```powershell
npm run build
```

## Contract Test

```powershell
cd contracts/SellerIdentityEscrow
cargo test
```

## Transaction Smoke Test

```powershell
npm run test:tx
```

The smoke test creates two Stellar testnet accounts, funds them through Friendbot, sends `1 XLM`, and writes `TRANSACTION_TEST_RESULT.json`.

## Network Details

- Network: testnet
- RPC URL: `https://soroban-testnet.stellar.org`
- Horizon URL: `https://horizon-testnet.stellar.org`
- Contract ID: not deployed yet; source included
- Asset issuers: PHPC/USDC modeled as SAC-ready escrow assets

## Team

- taylorsheeshablee-dotcom — @taylorsheeshablee-dotcom

## License

MIT
