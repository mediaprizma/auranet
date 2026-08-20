package com.humanity.ledger.shared

/**
 * Humanity Ledger Shared Kotlin Multiplatform Common Source Root.
 */
class HumanityWalletNode(val addressBytes: ByteArray) {
    fun getFormattedAddress(): String {
        return addressBytes.joinToString("") { "%02x".format(it) }
    }
}
