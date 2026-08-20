---
sessionId: session-260818-215355-1wj5
---

# Requirements

### Overview & Goals
Establish the foundational structure, cryptographic core, and mobile infrastructure for **Humanity Ledger**, and set up the validation/testing pipeline for physical Apple devices (iOS).

### Scope
- **In Scope**:
  - Implementation of core Rust data types (`Account`, `KeyPair`, `StateError`).
  - Kotlin Multiplatform mobile foundation under `mobile/`.
  - Detailed instructions and tooling scripts for building and testing on two physical Apple (iOS) devices.
- **Out of Scope**:
  - Full P2P consensus networking.
  - Production-ready UI screens.

### User Stories
- **As an iOS developer/tester**, I want to build and run the shared core on my two physical Apple devices so that I can verify state transitions and communication in real-world scenarios.

# Technical Design

### Current Implementation
The repository is currently empty except for `aura-net.iml`. No source directories (`core/`, `mobile/`, `specs/`, `scripts/`) exist yet.

### Key Decisions
- **Rust for Core Logic**: Ensures memory safety, zero-cost abstractions, and lack of runtime overhead, perfect for cross-compilation to Android/iOS mobile environments.
- **State-Only Ledger via Merkle Patricia Trie**: Storing only current balances and nonces (`Account` struct) rather than transaction history saves vast storage on mobile clients.
- **No C-Dependencies in Cryptography**: Utilizing pure Rust libraries (`ed25519-dalek`, `sha2`, `serde`, `thiserror`) to simplify cross-compilation toolchains for mobile platforms.

### Proposed Changes
1. **Rust Core Enhancements**: Add unit tests in `core/` for key generation, signing, verification, and state transitions.
2. **iOS Build Pipeline Setup**: Configure Kotlin Multiplatform for iOS (`iosX64`, `iosArm64`, `iosSimulatorArm64`) and provide scripts/instructions for compiling the Rust core via `cargo-lipo` or UniFFI bindings for iOS.
3. **Physical Device Verification Guide**: Document step-by-step instructions for deploying and testing the app on 2 physical Apple devices (iPhone/iPad) via Xcode.

### File Structure
- `core/Cargo.toml` (New)
- `core/src/lib.rs` (New)
- `specs/STATE_SPEC.md` (New)
- `mobile/build.gradle.kts` (New)
- `mobile/shared/src/commonMain/kotlin/...` (New)
- `scripts/` (New)

# Testing

### Validation Approach
- **Unit & Integration Tests**: Run `cargo test` in `core/` to verify cryptography and state logic.
- **Physical Apple Devices Testing**:
  - Connect 2 Apple devices via USB/Lightning/Type-C.
  - Open the Kotlin Multiplatform iOS project in Xcode.
  - Select each device as the run destination and deploy (requires a free or paid Apple Developer account / signing).
  - Verify wallet node initialization, address generation, and local state checks on both devices.

### Key Scenarios
- `cargo check` succeeds without warnings or compilation errors.
- `specs/STATE_SPEC.md` clearly outlines account structure and Merkle verification rules.
- Mobile multiplatform skeleton files are properly placed under `mobile/`.

# Delivery Steps

### ✓ Step 1: Create Project Skeleton and Core Module
- Create root directories `core/`, `mobile/`, `specs/`, `scripts/`.
- Initialize Rust library inside `core/` using `cargo init --lib`.
- Verify directory structure and initial files.

### ✓ Step 2: Configure Rust Core, State Specification, and Mobile Skeleton
- Configure `core/Cargo.toml` with required dependencies (`ed25519-dalek`, `sha2`, `serde`, `thiserror`).
- Create `specs/STATE_SPEC.md` defining the `Account` structure (`address`, `balance`, `nonce`) and Merkle Patricia Trie verification.
- Implement core data types (`state`, `crypto`, `errors`) and `Account::new()` in `core/src/lib.rs`.
- Set up Kotlin Multiplatform skeleton under `mobile/` (`build.gradle.kts`, `shared/src/commonMain/kotlin`).
- Run `cargo check` in `core/` and resolve any compilation errors.

###   Step 3: Set up iOS compilation and physical device deployment guide for 2 Apple devices
- Add unit tests for cryptographic key generation and account signing in `core/src/crypto.rs`.
- Document and provide instructions for integrating Rust into Kotlin Multiplatform for iOS (`iosArm64`).
- Provide step-by-step guide for deploying the app onto 2 physical Apple devices using Xcode and testing local wallet node operation.