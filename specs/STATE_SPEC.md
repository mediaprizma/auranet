# Humanity Ledger State Specification

## Architectural Principles
- **State-Only Ledger**: To support 500 million mobile devices with minimal storage and memory footprint, Humanity Ledger does not store historical transaction logs. Only the current global state (State Trie) is maintained.
- **Merkle Patricia Trie (MPT)**: State verification is performed via cryptographic accumulators / Merkle Patricia Tries, ensuring stateless or lightweight validation by mobile clients connected to regional Geo-Shards.

---

## Account Structure

Each account in the state tree is represented by the `Account` data structure:

```rust
pub struct Account {
    pub address: [u8; 32],
    pub balance: u64,
    pub nonce: u64,
}
```

- **`address`**: Ed25519 public key / derived identifier (32 bytes).
- **`balance`**: Current token balance in base units (u64).
- **`nonce`**: Transaction sequence counter to prevent replay attacks and order transfers (u64).

---

## State Transition & Verification
1. Transfers require a valid Ed25519 signature over the transaction payload (sender address, recipient address, amount, nonce).
2. The sender's account nonce must increment sequentially (`nonce += 1`).
3. State proofs are verified against the root hash of the global Merkle Patricia Trie.
