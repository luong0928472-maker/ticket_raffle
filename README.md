# Project Title

Ticket Raffle – A Soroban Smart Contract for Random Winner Selection on Stellar

## Project Vision

This project demonstrates a **fair and transparent on-chain raffle** built on Soroban and the Stellar blockchain. It provides:
- A smart contract that manages raffle creation, ticket purchases, and random winner selection
- Persistent on-chain storage of all raffle state and participant records
- Admin-controlled raffle lifecycle with verifiable randomness
- A foundation for building decentralized prize distribution systems on Stellar

---

## Description

A Soroban smart contract dApp that enables an admin to create a raffle with a ticket price and prize, allows users to buy tickets, and uses a pseudo-random on-chain mechanism to select a winner once the admin draws. All data is stored permanently on the Stellar blockchain, ensuring full transparency and auditability.

---

## Features

### 1. Admin-Controlled Raffle Creation
- Admin creates a raffle with a unique ID, ticket price, and prize amount
- Raffle state tracked on-chain (ticket price, prize, sold count, completion status)

### 2. Ticket Purchase
- Any user with a Stellar address can buy a ticket for an open raffle
- Each ticket is recorded with a sequential index and buyer address
- Each address can buy multiple tickets

### 3. Random Winner Drawing
- Admin draws a winner after ticket sales close
- Uses pseudo-random selection from on-chain block data (ledger sequence, timestamp, hash)
- Marks raffle as completed and records the winner

### 4. On-chain Transparency
- Raffle state, ticket holders, and winner results stored permanently on Stellar
- Anyone can query the contract to verify raffle status and results

### 5. Beginner-Friendly
- Clear, readable Rust code for Soroban
- Minimal, working example for learning Soroban development

---

## Contract

- **Network**: Stellar Testnet
- **Contract ID**: [CDA6OJEVM7SRLTZSVB7PFFA3SM2WCMLTTV3UABIDI3KHPAKBOYIEYAV7](https://stellar.expert/explorer/testnet/tx/cb90d2183d6dad8fd0f39db15a9c76e6b49caaaf161d7fc8cb39f5b4a304b3fc)

![screenshot](https://i.ibb.co/20fJMVSc/image.png)

---

## Future Scopes

### 1. Real Randomness via XDR Commit-Reveal
- Integrate a commit-reveal scheme for truly unpredictable randomness

### 2. Multiple Raffles
- Support concurrent active raffles with independent states

### 3. Token-Based Tickets
- Accept Soroban tokens (Soroban assets) as ticket payment instead of native XLM

### 4. Frontend dApp
- Build a simple web interface using React or plain HTML/JS for easier user interaction

### 5. Ticket Refund on No Winner
- Add logic to refund buyers if a raffle is cancelled or no winner is drawn

### 6. Royalty / Fee Mechanism
- Admin can set a percentage fee on the prize for contract sustainability

---

## Profile

- **Name:** luong0928472-maker
