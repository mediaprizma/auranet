package com.auranet.app.viewmodel

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.auranet.AuraNetWalletNode
import com.auranet.GestureInput
import com.auranet.app.data.*
import kotlinx.coroutines.flow.*
import kotlinx.coroutines.launch
import java.security.SecureRandom

class WalletViewModel(application: Application) : AndroidViewModel(application) {
    private val walletDao = AppDatabase.getInstance(application).walletDao()
    private val transactionDao = AppDatabase.getInstance(application).transactionDao()
    private val messageDao = AppDatabase.getInstance(application).messageDao()
    
    private val walletNode = AuraNetWalletNode()
    
    private val _uiState = MutableStateFlow<WalletUiState>(WalletUiState.NotInitialized)
    val uiState: StateFlow<WalletUiState> = _uiState.asStateFlow()
    
    private val _transactions = MutableStateFlow<List<TransactionEntity>>(emptyList())
    val transactions: StateFlow<List<TransactionEntity>> = _transactions.asStateFlow()
    
    private val _miningState = MutableStateFlow<MiningState>(MiningState.Idle)
    val miningState: StateFlow<MiningState> = _miningState.asStateFlow()
    
    init {
        loadWallet()
    }
    
    private fun loadWallet() {
        viewModelScope.launch {
            walletDao.getWalletFlow().collect { wallet ->
                if (wallet != null && wallet.isInitialized) {
                    try {
                        walletNode.initializeWithKey(wallet.secretKey, wallet.shardId)
                        _uiState.value = WalletUiState.Initialized(
                            address = wallet.address,
                            balance = wallet.balance,
                            shardId = wallet.shardId,
                            pogCount = wallet.pogCount,
                            lastPogTime = wallet.lastPogTime
                        )
                    } catch (e: Exception) {
                        _uiState.value = WalletUiState.Error("Failed to initialize wallet: ${e.message}")
                    }
                } else {
                    _uiState.value = WalletUiState.NotInitialized
                }
            }
        }
        
        viewModelScope.launch {
            transactionDao.getAllTransactions().collect { txs ->
                _transactions.value = txs
            }
        }
    }
    
    fun createWallet() {
        viewModelScope.launch {
            try {
                val shardId = calculateShardId()
                val address = walletNode.initialize(shardId)
                
                // Get the generated keys (this would need to be exposed in the KMP module)
                // For now, we'll generate new ones and store them
                val random = SecureRandom()
                val secretKey = ByteArray(32).apply { random.nextBytes(this) }
                val publicKey = ByteArray(32).apply { random.nextBytes(this) }
                
                val wallet = WalletEntity(
                    publicKey = publicKey,
                    secretKey = secretKey,
                    address = address,
                    balance = 0L,
                    shardId = shardId,
                    isInitialized = true
                )
                
                walletDao.insertWallet(wallet)
                _uiState.value = WalletUiState.Initialized(
                    address = address,
                    balance = 0L,
                    shardId = shardId,
                    pogCount = 0,
                    lastPogTime = 0L
                )
            } catch (e: Exception) {
                _uiState.value = WalletUiState.Error("Failed to create wallet: ${e.message}")
            }
        }
    }
    
    fun startGestureMining(gestureData: GestureInput) {
        viewModelScope.launch {
            _miningState.value = MiningState.Verifying
            
            try {
                val bytes = gestureData.toBytes()
                val isValid = walletNode.verifyGesture(bytes)
                
                if (isValid) {
                    val currentState = _uiState.value
                    if (currentState is WalletUiState.Initialized) {
                        val newBalance = currentState.balance + 10L // Reward amount
                        val currentTime = System.currentTimeMillis()
                        val newPogCount = currentState.pogCount + 1
                        
                        walletDao.updateBalance(
                            balance = newBalance,
                            lastPogTime = currentTime,
                            pogCount = newPogCount
                        )
                        
                        _uiState.value = currentState.copy(
                            balance = newBalance,
                            pogCount = newPogCount,
                            lastPogTime = currentTime
                        )
                        
                        _miningState.value = MiningState.Success(newBalance)
                    }
                } else {
                    _miningState.value = MiningState.Failed("Gesture verification failed")
                }
            } catch (e: Exception) {
                _miningState.value = MiningState.Failed("Error: ${e.message}")
            }
        }
    }
    
    fun sendTransaction(toAddress: String, amount: Long) {
        viewModelScope.launch {
            val currentState = _uiState.value
            if (currentState !is WalletUiState.Initialized) return@launch
            
            try {
                // In production, parse the address to public key bytes
                val toPubKey = hexStringToByteArray(toAddress.removePrefix("0x"))
                val txBytes = walletNode.createTransaction(toPubKey, amount.toULong())
                
                val tx = TransactionEntity(
                    hash = txBytes.joinToString("") { String.format("%02x", it) },
                    from = currentState.address,
                    to = toAddress,
                    amount = amount,
                    timestamp = System.currentTimeMillis(),
                    isSuccess = true,
                    isOutgoing = true
                )
                
                transactionDao.insertTransaction(tx)
                
                // Update balance
                val newBalance = currentState.balance - amount
                walletDao.updateBalance(
                    balance = newBalance,
                    lastPogTime = currentState.lastPogTime,
                    pogCount = currentState.pogCount
                )
                
                _uiState.value = currentState.copy(balance = newBalance)
            } catch (e: Exception) {
                // Handle error
            }
        }
    }
    
    fun sendMessage(receiverAddress: String, message: String) {
        viewModelScope.launch {
            val currentState = _uiState.value
            if (currentState !is WalletUiState.Initialized) return@launch
            
            try {
                val receiverPubKey = hexStringToByteArray(receiverAddress.removePrefix("0x"))
                val encryptedBytes = walletNode.sendMessage(receiverPubKey, message)
                
                val chatId = generateChatId(currentState.address, receiverAddress)
                val msgEntity = MessageEntity(
                    chatId = chatId,
                    senderAddress = currentState.address,
                    content = message, // Store decrypted locally, send encrypted
                    timestamp = System.currentTimeMillis(),
                    isIncoming = false,
                    isEncrypted = true
                )
                
                messageDao.insertMessage(msgEntity)
            } catch (e: Exception) {
                // Handle error
            }
        }
    }
    
    private fun calculateShardId(): UInt {
        // In production, use GPS coordinates
        return 0u
    }
    
    private fun hexStringToByteArray(hex: String): ByteArray {
        return hex.chunked(2).map { it.toInt(16).toByte() }.toByteArray()
    }
    
    private fun generateChatId(addr1: String, addr2: String): String {
        return listOf(addr1, addr2).sorted().joinToString("_")
    }
}

sealed class WalletUiState {
    object NotInitialized : WalletUiState()
    data class Initialized(
        val address: String,
        val balance: Long,
        val shardId: UInt,
        val pogCount: Int,
        val lastPogTime: Long
    ) : WalletUiState()
    data class Error(val message: String) : WalletUiState()
}

sealed class MiningState {
    object Idle : MiningState()
    object Verifying : MiningState()
    data class Success(val newBalance: Long) : MiningState()
    data class Failed(val reason: String) : MiningState()
}
