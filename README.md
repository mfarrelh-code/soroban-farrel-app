# Farrel Corp Expense Tracker DApp

**Farrel Corp Expense Tracker DApp** - Blockchain-Based Decentralized Personal Expense Management System

## Project Description

Farrel Corp Expense Tracker DApp is a decentralized smart contract solution built on the Stellar blockchain using Soroban SDK. It provides a secure, immutable platform for managing personal expenses directly on the blockchain. The contract ensures that your financial data is stored transparently and is only manageable through predefined smart contract functions, eliminating reliance on centralized database providers.

The system allows users to add expenses, view all recorded expenses, calculate total spending, and delete expenses — leveraging the efficiency and security of the Stellar network. Each expense is uniquely identified and stored within the contract's instance storage, ensuring data persistence and reliability.

## Project Vision

Our vision is to revolutionize personal finance management in the digital age by:

- **Decentralizing Finance Data**: Moving expense tracking from centralized apps to a global, distributed blockchain
- **Ensuring Ownership**: Empowering users to have complete control and ownership over their financial records
- **Guaranteeing Immutability**: Providing a permanent, tamper-proof record of expenses that cannot be altered by third parties
- **Enhancing Privacy**: Leveraging blockchain security to protect personal financial information from unauthorized access
- **Building Trustless Systems**: Creating a platform where financial data integrity is guaranteed by code, not by company promises

We envision a future where personal financial records are truly owned by individuals, enabling full autonomy over their financial history.

## Key Features

### 1. **Add Expense**
- Record a new expense with title, amount, and category
- Automated unique ID generation for each expense
- Persistent storage on the Stellar blockchain

### 2. **View All Expenses**
- Fetch all stored expenses in a single call
- Structured data representation for easy frontend integration
- Real-time synchronization with the blockchain state

### 3. **Calculate Total Spending**
- Get the total sum of all recorded expense amounts
- Instant on-chain calculation without off-chain processing

### 4. **Delete Expense**
- Remove a specific expense using its unique ID
- Permanent removal from the contract storage
- Immediate update of the expense list after deletion

## Contract Details

> **Important**
> CONTRACT ID: `[CCHZP24LFKXCHSQYH3AQN2ADHN6BZJHAEQPVMAQSQSQ6ZMELIZ5FS55A]`
> NETWORK: Stellar Testnet

## Project Structure

```
stellar-expense-tracker/
├── contracts/
│   └── expense_tracker/
│       └── src/
│           └── lib.rs        # Smart contract code
├── frontend/                 # Frontend application
├── Cargo.toml
└── README.md
```

## Smart Contract Functions

| Function | Parameters | Returns | Description |
|---|---|---|---|
| `get_expenses` | `env` | `Vec<Expense>` | Returns all recorded expenses |
| `add_expense` | `env, title, amount, category` | `String` | Adds a new expense |
| `delete_expense` | `env, id` | `String` | Deletes an expense by ID |
| `get_total` | `env` | `u64` | Returns the total sum of all expense amounts |

## Data Structure

```rust
pub struct Expense {
    id: u64,          // Unique identifier (auto-generated)
    title: String,    // Name of the expense
    amount: u64,      // Amount spent (in smallest unit)
    category: String, // Category (e.g., Food, Transport, Bills)
}
```

## How to Deploy

### 1. Create Wallet
```bash
stellar keys generate your-wallet-name --network testnet --fund
```

### 2. Build Smart Contract
```bash
stellar contract build
```

### 3. Deploy to Testnet
```bash
stellar contract deploy \
  --source-account your-wallet-name \
  --network testnet \
  --wasm target/wasm32-unknown-unknown/release/expense_tracker.wasm
```

## Tech Stack

- **Blockchain**: Stellar (Soroban SDK)
- **Smart Contract Language**: Rust
- **Network**: Stellar Testnet
- **Frontend**: HTML / JavaScript / Stellar SDK

---

**Farrel Corp Expense Tracker DApp** - Your Financial Records, Secured on the Blockchain
