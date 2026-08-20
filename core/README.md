# AuraNet Core

Rust core library for AuraNet - Decentralized mobile blockchain network.

## Features

- **Proof-of-Gesture (PoG)**: Biometric verification through gesture analysis
- **State-Only Ledger**: Stores only current account states (~50-100MB)
- **Fractal Geo-Sharding**: Geographic-based network partitioning
- **E2EE Chat**: End-to-end encrypted messaging between wallets
- **Ed25519 Cryptography**: Secure signatures and hashing

## Building

```bash
# Build the library
cargo build --release

# Run tests
cargo test

# Generate UniFFI bindings for Kotlin/Swift
cargo run --bin uniffi-bindgen generate --library target/release/libauranet_core.so --language kotlin --out-dir ../mobile/src/commonMain/kotlin
```

## Architecture

```
core/
├── src/
│   ├── lib.rs           # Main library entry point
│   ├── crypto/          # Cryptography (ed25519, SHA-2, BLAKE3)
│   ├── ledger/          # State-Only Ledger implementation
│   ├── pog/             # Proof-of-Gesture verification
│   ├── network/         # P2P networking (libp2p)
│   ├── chat/            # E2EE chat (Noise Protocol)
│   └── proto/           # Protobuf generated code
├── proto/
│   └── auranet.proto    # Protocol buffer definitions
└── Cargo.toml
```

## Mobile Integration

The core library exposes FFI bindings via UniFFI for:
- Kotlin (Android/iOS via KMP)
- Swift (iOS native)

See `../mobile/` for Kotlin Multiplatform integration.
