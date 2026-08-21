package com.auranet

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.GlobalScope
import kotlinx.datetime.Clock
import kotlin.random.Random
import kotlin.math.pow

/**
 * Полностью нативная реализация узла AuraNet на Kotlin.
 * Эмулирует работу блокчейна, PoG майнинг и чат без зависимостей от Rust.
 */
class AuraNetWalletNode {

    // Состояние кошелька
    private var privateKey: ByteArray = ByteArray(32) { Random.nextInt(256).toByte() }
    private var publicKey: ByteArray = ByteArray(32) { Random.nextInt(256).toByte() }
    private var address: String = "AURA_" + publicKey.joinToString("") { "%02X".format(it) }.take(16)
    
    private val _balance = MutableStateFlow(0.0)
    val balance: StateFlow<Double> = _balance.asStateFlow()

    private val _miningState = MutableStateFlow<MiningState>(MiningState.Idle)
    val miningState: StateFlow<MiningState> = _miningState.asStateFlow()

    private val _chatMessages = MutableStateFlow<List<ChatMessage>>(emptyList())
    val chatMessages: StateFlow<List<ChatMessage>> = _chatMessages.asStateFlow()

    private val _transactions = MutableStateFlow<List<Transaction>>(emptyList())
    val transactions: StateFlow<List<Transaction>> = _transactions.asStateFlow()

    private var currentShardId: Int = Random.nextInt(0, 100)

    init {
        // Начисляем стартовый бонус за регистрацию
        _balance.value = 100.0
    }

    fun getAddress(): String = address
    fun getPublicKey(): String = publicKey.joinToString("") { "%02X".format(it) }
    fun getBalance(): Double = _balance.value
    fun getShardId(): Int = currentShardId

    /**
     * Запуск майнинга через жест (Proof-of-Gesture)
     * Для теста длится 5 секунд, в продакшене можно увеличить.
     */
    suspend fun verifyGesture(gestureData: GestureInput): PoGResult {
        _miningState.value = MiningState.Mining(progress = 0)
        
        // Эмуляция анализа жеста
        for (i in 1..10) {
            kotlinx.coroutines.delay(500) // 5 секунд всего
            _miningState.value = MiningState.Mining(progress = i * 10)
        }

        // Проверка качества жеста (эмуляция)
        val score = gestureData.calculateScore()
        val isSuccess = score > 50

        return if (isSuccess) {
            val reward = 5.0 + Random.nextDouble(0.0, 2.0)
            _balance.value += reward
            _miningState.value = MiningState.Success(reward)
            PoGResult.Success(reward, "Жест принят! Награда начислена.")
        } else {
            _miningState.value = MiningState.Failed("Слишком слабый жест. Попробуйте четче.")
            PoGResult.Failure("Жест не распознан или слишком простой.")
        }
    }

    fun createTransaction(toAddress: String, amount: Double, memo: String): Transaction {
        require(amount > 0) { "Сумма должна быть положительной" }
        require(amount <= _balance.value) { "Недостаточно средств" }
        require(toAddress.isNotEmpty()) { "Адрес получателя пуст" }

        val tx = Transaction(
            hash = "tx_" + System.currentTimeMillis() + "_" + Random.nextInt(1000),
            from = address,
            to = toAddress,
            amount = amount,
            timestamp = Clock.System.now(),
            status = TransactionStatus.Pending,
            memo = memo
        )

        _transactions.value = _transactions.value + tx
        _balance.value -= amount
        
        // Эмуляция подтверждения транзакции
        GlobalScope.launch {
            kotlinx.coroutines.delay(2000)
            val confirmedTx = tx.copy(status = TransactionStatus.Confirmed)
            _transactions.value = _transactions.value.map { 
                if (it.hash == tx.hash) confirmedTx else it 
            }
        }

        return tx
    }

    fun sendMessage(toAddress: String, content: String) {
        val message = ChatMessage(
            id = System.currentTimeMillis().toString(),
            sender = address,
            receiver = toAddress,
            content = "[ENCRYPTED] $content", // Эмуляция шифрования
            timestamp = Clock.System.now(),
            isEncrypted = true
        )
        _chatMessages.value = _chatMessages.value + message
    }

    fun getRecentTransactions(limit: Int = 10): List<Transaction> {
        return _transactions.value.sortedByDescending { it.timestamp.toEpochMilliseconds() }.take(limit)
    }
}

// --- Модели данных ---

data class GestureInput(
    val points: List<Pair<Float, Float>>,
    val accelerometer: List<Float>,
    val gyroscope: List<Float>
) {
    // Простая эмуляция оценки качества жеста
    fun calculateScore(): Int {
        if (points.size < 5) return 20
        val pathLength = points.zipWithNext { a, b -> 
            kotlin.math.sqrt((b.first - a.first).pow(2) + (b.second - a.second).pow(2)) 
        }.sum()
        return (pathLength * 10).toInt().coerceIn(0, 100)
    }
    
    private fun Float.pow(power: Int): Float = kotlin.math.pow(this.toDouble(), power.toDouble()).toFloat()
}

sealed class MiningState {
    object Idle : MiningState()
    data class Mining(val progress: Int) : MiningState()
    data class Success(val reward: Double) : MiningState()
    data class Failed(val reason: String) : MiningState()
}

sealed class PoGResult {
    data class Success(val reward: Double, val message: String) : PoGResult()
    data class Failure(val reason: String) : PoGResult()
}

data class Transaction(
    val hash: String,
    val from: String,
    val to: String,
    val amount: Double,
    val timestamp: kotlinx.datetime.Instant,
    val status: TransactionStatus,
    val memo: String = ""
)

enum class TransactionStatus { Pending, Confirmed, Failed }

data class ChatMessage(
    val id: String,
    val sender: String,
    val receiver: String,
    val content: String,
    val timestamp: kotlinx.datetime.Instant,
    val isEncrypted: Boolean
)
