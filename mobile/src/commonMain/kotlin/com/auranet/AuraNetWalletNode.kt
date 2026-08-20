package com.auranet

import auranet.AuraNetConfig
import auranet.AuraNetNode
import auranet.PoGResult
import auranet.generateKeypair
import auranet.verifyGestureStandalone

/**
 * AuraNet Wallet Node - Main interface for mobile apps
 * 
 * Provides access to:
 * - Proof-of-Gesture verification
 * - State-Only Ledger transactions
 * - E2EE Chat messaging
 * - Geographic sharding
 */
class AuraNetWalletNode {
    private var node: AuraNetNode? = null
    
    /**
     * Initialize a new wallet with generated keys
     */
    fun initialize(shardId: UInt = 0u): String {
        val secretKey = generateKeypair()
        val config = AuraNetConfig(
            shardId = shardId,
            maxAccounts = 10000UL,
            pogIntervalSecs = 7200UL,
            minPogConfidence = 0.85f
        )
        
        try {
            node = AuraNetNode(config, secretKey)
            return getAddress()
        } catch (e: Exception) {
            throw RuntimeException("Failed to initialize wallet: ${e.message}")
        }
    }
    
    /**
     * Initialize wallet with existing secret key
     */
    fun initializeWithKey(secretKey: ByteArray, shardId: UInt = 0u): String {
        val config = AuraNetConfig(
            shardId = shardId,
            maxAccounts = 10000UL,
            pogIntervalSecs = 7200UL,
            minPogConfidence = 0.85f
        )
        
        try {
            node = AuraNetNode(config, secretKey)
            return getAddress()
        } catch (e: Exception) {
            throw RuntimeException("Failed to initialize wallet: ${e.message}")
        }
    }
    
    /**
     * Get wallet address (hex string)
     */
    fun getAddress(): String {
        return node?.getAddress() ?: throw IllegalStateException("Wallet not initialized")
    }
    
    /**
     * Get public key bytes
     */
    fun getPublicKey(): ByteArray {
        return node?.getPublicKey() ?: throw IllegalStateException("Wallet not initialized")
    }
    
    /**
     * Get current balance
     */
    fun getBalance(): ULong {
        return node?.getBalance() ?: 0UL
    }
    
    /**
     * Get geographic shard ID
     */
    fun getShardId(): UInt {
        return node?.getShardId() ?: 0u
    }
    
    /**
     * Verify proof-of-gesture and receive reward if valid
     * 
     * @param gestureData Serialized GestureInput data from sensors
     * @return true if gesture is valid and rewarded
     */
    fun verifyGesture(gestureData: ByteArray): Boolean {
        return node?.verifyGesture(gestureData) ?: false
    }
    
    /**
     * Standalone gesture verification (without wallet)
     */
    fun verifyGestureStandalone(gestureData: ByteArray, minConfidence: Float = 0.85f): PoGResult {
        return verifyGestureStandalone(gestureData, minConfidence)
    }
    
    /**
     * Create and sign a transaction
     * 
     * @param to receiver public key bytes
     * @param amount amount to send
     * @return serialized transaction bytes
     */
    fun createTransaction(to: ByteArray, amount: ULong): ByteArray {
        return node?.createTransaction(to, amount) 
            ?: throw IllegalStateException("Wallet not initialized")
    }
    
    /**
     * Process incoming transaction
     * 
     * @param txBytes serialized transaction bytes
     * @return true if transaction was processed successfully
     */
    fun processTransaction(txBytes: ByteArray): Boolean {
        return node?.processTransaction(txBytes) 
            ?: throw IllegalStateException("Wallet not initialized")
    }
    
    /**
     * Send encrypted E2EE message
     * 
     * @param receiverPubkey recipient's public key
     * @param message plaintext message
     * @return encrypted message bytes
     */
    fun sendMessage(receiverPubkey: ByteArray, message: String): ByteArray {
        return node?.sendMessage(receiverPubkey, message)
            ?: throw IllegalStateException("Wallet not initialized")
    }
    
    /**
     * Receive and decrypt E2EE message
     * 
     * @param encryptedMsg encrypted message bytes
     * @return decrypted plaintext message
     */
    fun receiveMessage(encryptedMsg: ByteArray): String {
        return node?.receiveMessage(encryptedMsg)
            ?: throw IllegalStateException("Wallet not initialized")
    }
}

/**
 * Gesture data wrapper for mobile sensor input
 */
data class GestureInput(
    val trajectoryX: List<Float>,
    val trajectoryY: List<Float>,
    val accelerometerX: List<Float>,
    val accelerometerY: List<Float>,
    val accelerometerZ: List<Float>,
    val gyroscopeX: List<Float>,
    val gyroscopeY: List<Float>,
    val gyroscopeZ: List<Float>,
    val startTime: Long,
    val endTime: Long
) {
    /**
     * Serialize gesture data to bytes for Rust processing
     */
    fun toBytes(): ByteArray {
        // Simple serialization - in production use protobuf
        val json = buildString {
            append("{\"trajectory_x\":[")
            append(trajectoryX.joinToString(","))
            append("],\"trajectory_y\":[")
            append(trajectoryY.joinToString(","))
            append("],\"accelerometer_x\":[")
            append(accelerometerX.joinToString(","))
            append("],\"accelerometer_y\":[")
            append(accelerometerY.joinToString(","))
            append("],\"accelerometer_z\":[")
            append(accelerometerZ.joinToString(","))
            append("],\"gyroscope_x\":[")
            append(gyroscopeX.joinToString(","))
            append("],\"gyroscope_y\":[")
            append(gyroscopeY.joinToString(","))
            append("],\"gyroscope_z\":[")
            append(gyroscopeZ.joinToString(","))
            append("],\"start_time\":$startTime,\"end_time\":$endTime}")
        }
        return json.encodeToByteArray()
    }
    
    companion object {
        /**
         * Deserialize gesture data from bytes
         */
        fun fromBytes(bytes: ByteArray): GestureInput {
            val json = bytes.decodeToString()
            // Simple deserialization - in production use protobuf
            // This is a placeholder - implement proper JSON parsing
            throw NotImplementedError("Use protobuf deserialization in production")
        }
    }
}

/**
 * Calculate geographic shard ID for given coordinates
 */
fun getShardForCoordinates(latitude: Double, longitude: Double): UInt {
    val latGrid = ((latitude + 90.0) / 10.0).toInt().toUInt()
    val lonGrid = ((longitude + 180.0) / 20.0).toInt().toUInt()
    return latGrid * 18u + lonGrid
}
