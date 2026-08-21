package com.auranet.app.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import com.auranet.GestureInput
import com.auranet.app.ui.theme.AuraBackground
import com.auranet.app.ui.theme.AuraError
import com.auranet.app.ui.theme.AuraPrimary
import com.auranet.app.ui.theme.AuraSuccess
import com.auranet.app.ui.theme.AuraSurface
import com.auranet.app.viewmodel.MiningState
import com.auranet.app.viewmodel.WalletUiState
import com.auranet.app.viewmodel.WalletViewModel
import kotlinx.coroutines.launch
import kotlin.math.min

@Composable
fun WalletScreen(
    viewModel: WalletViewModel = viewModel(),
    onNavigateToChat: () -> Unit,
    onNavigateToMining: () -> Unit
) {
    val uiState by viewModel.uiState.collectAsState()
    val transactions by viewModel.transactions.collectAsState()
    
    when (val state = uiState) {
        is WalletUiState.NotInitialized -> {
            NotInitializedScreen(onCreateWallet = { viewModel.createWallet() })
        }
        is WalletUiState.Initialized -> {
            WalletContent(
                address = state.address,
                balance = state.balance,
                pogCount = state.pogCount,
                lastPogTime = state.lastPogTime,
                transactions = transactions,
                onSendClick = { /* TODO: Implement send dialog */ },
                onReceiveClick = { /* TODO: Implement receive dialog */ },
                onMiningClick = onNavigateToMining,
                onChatClick = onNavigateToChat
            )
        }
        is WalletUiState.Error -> {
            ErrorScreen(message = state.message, onRetry = { viewModel.createWallet() })
        }
    }
}

@Composable
fun NotInitializedScreen(onCreateWallet: () -> Unit) {
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(AuraBackground)
            .padding(24.dp),
        contentAlignment = Alignment.Center
    ) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(16.dp)
        ) {
            Icon(
                imageVector = Icons.Default.AccountBalanceWallet,
                contentDescription = null,
                tint = AuraPrimary,
                modifier = Modifier.size(80.dp)
            )
            
            Text(
                text = "Welcome to AuraNet",
                style = MaterialTheme.typography.headlineMedium,
                color = Color.White,
                fontWeight = FontWeight.Bold
            )
            
            Text(
                text = "Create your decentralized wallet and start mining with Proof-of-Gesture",
                style = MaterialTheme.typography.bodyLarge,
                color = Color.White.copy(alpha = 0.7f),
                modifier = Modifier.padding(horizontal = 24.dp)
            )
            
            Spacer(modifier = Modifier.height(24.dp))
            
            Button(
                onClick = onCreateWallet,
                modifier = Modifier
                    .fillMaxWidth()
                    .height(56.dp),
                shape = RoundedCornerShape(16.dp)
            ) {
                Text("Create Wallet", style = MaterialTheme.typography.titleMedium)
            }
        }
    }
}

@Composable
fun WalletContent(
    address: String,
    balance: Long,
    pogCount: Int,
    lastPogTime: Long,
    transactions: List<Any>,
    onSendClick: () -> Unit,
    onReceiveClick: () -> Unit,
    onMiningClick: () -> Unit,
    onChatClick: () -> Unit
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(AuraBackground)
            .padding(16.dp)
    ) {
        // Header
        Text(
            text = "AuraNet Wallet",
            style = MaterialTheme.typography.headlineSmall,
            color = Color.White,
            fontWeight = FontWeight.Bold
        )
        
        Spacer(modifier = Modifier.height(24.dp))
        
        // Balance Card
        Card(
            modifier = Modifier.fillMaxWidth(),
            colors = CardDefaults.cardColors(containerColor = AuraSurface),
            shape = RoundedCornerShape(20.dp)
        ) {
            Column(
                modifier = Modifier.padding(24.dp),
                horizontalAlignment = Alignment.CenterHorizontally
            ) {
                Text(
                    text = "Total Balance",
                    style = MaterialTheme.typography.bodyMedium,
                    color = Color.White.copy(alpha = 0.7f)
                )
                
                Text(
                    text = String.format("%.2f ANET", balance.toFloat()),
                    style = MaterialTheme.typography.displaySmall,
                    color = Color.White,
                    fontWeight = FontWeight.Bold
                )
                
                Spacer(modifier = Modifier.height(8.dp))
                
                Chip(
                    onClick = {},
                    label = { Text("$pogCount Gestures Verified") },
                    colors = ChipDefaults.chipColors(containerColor = AuraPrimary)
                )
            }
        }
        
        Spacer(modifier = Modifier.height(16.dp))
        
        // Address Card
        Card(
            modifier = Modifier.fillMaxWidth(),
            colors = CardDefaults.cardColors(containerColor = AuraSurface),
            shape = RoundedCornerShape(16.dp)
        ) {
            Row(
                modifier = Modifier.padding(16.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Column {
                    Text(
                        text = "Your Address",
                        style = MaterialTheme.typography.bodySmall,
                        color = Color.White.copy(alpha = 0.7f)
                    )
                    Text(
                        text = "0x${address.take(8)}...${address.takeLast(8)}",
                        style = MaterialTheme.typography.bodyMedium,
                        color = Color.White
                    )
                }
                IconButton(onClick = { /* Copy address */ }) {
                    Icon(Icons.Default.ContentCopy, contentDescription = "Copy", tint = Color.White)
                }
            }
        }
        
        Spacer(modifier = Modifier.height(16.dp))
        
        // Action Buttons
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            ActionButton(icon = Icons.Default.Send, label = "Send", onClick = onSendClick)
            ActionButton(icon = Icons.Default.Download, label = "Receive", onClick = onReceiveClick)
            ActionButton(icon = Icons.Default.TrendingUp, label = "Mine", onClick = onMiningClick)
            ActionButton(icon = Icons.Default.Chat, label = "Chat", onClick = onChatClick)
        }
        
        Spacer(modifier = Modifier.height(24.dp))
        
        // Transactions
        Text(
            text = "Recent Transactions",
            style = MaterialTheme.typography.titleMedium,
            color = Color.White,
            fontWeight = FontWeight.SemiBold
        )
        
        Spacer(modifier = Modifier.height(12.dp))
        
        if (transactions.isEmpty()) {
            Text(
                text = "No transactions yet",
                style = MaterialTheme.typography.bodyMedium,
                color = Color.White.copy(alpha = 0.5f)
            )
        } else {
            LazyColumn {
                items(transactions) { tx ->
                    TransactionItem(transaction = tx)
                }
            }
        }
    }
}

@Composable
fun ActionButton(icon: androidx.compose.ui.graphics.vector.ImageVector, label: String, onClick: () -> Unit) {
    Column(
        modifier = Modifier
            .weight(1f)
            .clickable(onClick = onClick),
        horizontalAlignment = Alignment.CenterHorizontally
    ) {
        Box(
            modifier = Modifier
                .size(56.dp)
                .background(AuraSurface, CircleShape),
            contentAlignment = Alignment.Center
        ) {
            Icon(
                imageVector = icon,
                contentDescription = label,
                tint = AuraPrimary,
                modifier = Modifier.size(24.dp)
            )
        }
        Spacer(modifier = Modifier.height(8.dp))
        Text(
            text = label,
            style = MaterialTheme.typography.bodySmall,
            color = Color.White
        )
    }
}

@Composable
fun TransactionItem(transaction: Any) {
    // Placeholder for transaction item
    Card(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 4.dp),
        colors = CardDefaults.cardColors(containerColor = AuraSurface),
        shape = RoundedCornerShape(12.dp)
    ) {
        Row(
            modifier = Modifier.padding(16.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Column {
                Text("Transaction", color = Color.White, style = MaterialTheme.typography.bodyMedium)
                Text("Just now", color = Color.White.copy(alpha = 0.5f), style = MaterialTheme.typography.bodySmall)
            }
            Text("-0.00 ANET", color = AuraError, style = MaterialTheme.typography.bodyMedium)
        }
    }
}

@Composable
fun ErrorScreen(message: String, onRetry: () -> Unit) {
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(AuraBackground)
            .padding(24.dp),
        contentAlignment = Alignment.Center
    ) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(16.dp)
        ) {
            Icon(
                imageVector = Icons.Default.Error,
                contentDescription = null,
                tint = AuraError,
                modifier = Modifier.size(64.dp)
            )
            
            Text(
                text = message,
                style = MaterialTheme.typography.bodyLarge,
                color = Color.White
            )
            
            Button(onClick = onRetry) {
                Text("Retry")
            }
        }
    }
}
