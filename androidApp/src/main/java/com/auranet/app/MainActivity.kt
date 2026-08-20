package com.auranet.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import com.auranet.app.ui.screens.*
import com.auranet.app.ui.theme.AuraNetTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        
        setContent {
            AuraNetTheme {
                Surface(
                    modifier = Modifier.fillMaxSize(),
                    color = MaterialTheme.colorScheme.background
                ) {
                    AppNavigation()
                }
            }
        }
    }
}

@Composable
fun AppNavigation() {
    val navController = rememberNavController()
    
    NavHost(
        navController = navController,
        startDestination = "wallet"
    ) {
        composable("wallet") {
            WalletScreen(
                onNavigateToChat = { navController.navigate("chat_list") },
                onNavigateToMining = { navController.navigate("mining") }
            )
        }
        
        composable("mining") {
            MiningScreen(
                onNavigateBack = { navController.popBackStack() }
            )
        }
        
        composable("chat_list") {
            ChatListScreen(
                onChatClick = { address -> navController.navigate("chat/$address") },
                onNavigateBack = { navController.popBackStack() }
            )
        }
        
        composable("chat/{address}") { backStackEntry ->
            val address = backStackEntry.arguments?.getString("address") ?: return@composable
            ChatItemScreen(
                receiverAddress = address,
                onNavigateBack = { navController.popBackStack() }
            )
        }
    }
}
