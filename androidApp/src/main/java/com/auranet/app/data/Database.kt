package com.auranet.app.data

import android.content.Context
import androidx.room.*
import kotlinx.coroutines.flow.Flow

@Entity(tableName = "wallet")
data class WalletEntity(
    @PrimaryKey val id: Int = 0,
    val publicKey: ByteArray,
    val secretKey: ByteArray,
    val address: String,
    val balance: Long = 0L,
    val shardId: UInt = 0u,
    val isInitialized: Boolean = false,
    val lastPogTime: Long = 0L,
    val pogCount: Int = 0
)

@Dao
interface WalletDao {
    @Query("SELECT * FROM wallet WHERE id = :id")
    suspend fun getWallet(id: Int = 0): WalletEntity?

    @Query("SELECT * FROM wallet WHERE id = :id")
    fun getWalletFlow(id: Int = 0): Flow<WalletEntity?>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun insertWallet(wallet: WalletEntity)

    @Update
    suspend fun updateWallet(wallet: WalletEntity)

    @Query("UPDATE wallet SET balance = :balance, lastPogTime = :lastPogTime, pogCount = :pogCount WHERE id = :id")
    suspend fun updateBalance(id: Int = 0, balance: Long, lastPogTime: Long, pogCount: Int)
}

@Database(entities = [WalletEntity::class], version = 1)
abstract class AppDatabase : RoomDatabase() {
    abstract fun walletDao(): WalletDao

    companion object {
        @Volatile private var INSTANCE: AppDatabase? = null

        fun getInstance(context: Context): AppDatabase {
            return INSTANCE ?: synchronized(this) {
                val instance = Room.databaseBuilder(
                    context.applicationContext,
                    AppDatabase::class.java,
                    "auranet_database"
                ).build()
                INSTANCE = instance
                instance
            }
        }
    }
}

@Entity(tableName = "transactions")
data class TransactionEntity(
    @PrimaryKey(autoGenerate = true) val id: Long = 0,
    val hash: String,
    val from: String,
    val to: String,
    val amount: Long,
    val timestamp: Long,
    val isSuccess: Boolean,
    val isOutgoing: Boolean
)

@Dao
interface TransactionDao {
    @Query("SELECT * FROM transactions ORDER BY timestamp DESC")
    fun getAllTransactions(): Flow<List<TransactionEntity>>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun insertTransaction(transaction: TransactionEntity)

    @Query("DELETE FROM transactions")
    suspend fun deleteAll()
}

@Entity(tableName = "messages")
data class MessageEntity(
    @PrimaryKey(autoGenerate = true) val id: Long = 0,
    val chatId: String,
    val senderAddress: String,
    val content: String,
    val timestamp: Long,
    val isIncoming: Boolean,
    val isEncrypted: Boolean = true
)

@Dao
interface MessageDao {
    @Query("SELECT * FROM messages WHERE chatId = :chatId ORDER BY timestamp ASC")
    fun getMessagesForChat(chatId: String): Flow<List<MessageEntity>>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun insertMessage(message: MessageEntity)

    @Query("DELETE FROM messages WHERE chatId = :chatId")
    suspend fun deleteChat(chatId: String)
}
