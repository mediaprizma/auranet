package com.auranet.app.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import com.auranet.GestureInput
import com.auranet.app.ui.theme.*
import com.auranet.app.viewmodel.MiningState
import com.auranet.app.viewmodel.WalletViewModel
import kotlinx.coroutines.launch
import kotlin.math.min

@Composable
fun MiningScreen(
    viewModel: WalletViewModel = viewModel(),
    onNavigateBack: () -> Unit
) {
    val miningState by viewModel.miningState.collectAsState()
    var timeLeft by remember { mutableStateOf(60) } // 60 seconds for testing
    var isDrawing by remember { mutableStateOf(false) }
    val trajectoryPoints = remember { mutableStateListOf<Pair<Float, Float>>() }
    val coroutineScope = rememberCoroutineScope()
    
    // Timer for mining window
    LaunchedEffect(miningState) {
        if (miningState is MiningState.Idle) {
            while (timeLeft > 0) {
                kotlinx.coroutines.delay(1000)
                timeLeft--
            }
            if (timeLeft == 0 && !isDrawing) {
                // Time expired
            }
        }
    }
    
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(AuraBackground)
            .padding(16.dp)
    ) {
        // Header
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            IconButton(onClick = onNavigateBack) {
                Icon(Icons.Default.ArrowBack, contentDescription = "Back", tint = Color.White)
            }
            
            Text(
                text = "Proof-of-Gesture Mining",
                style = MaterialTheme.typography.titleLarge,
                color = Color.White,
                fontWeight = FontWeight.Bold
            )
            
            Spacer(modifier = Modifier.width(48.dp))
        }
        
        Spacer(modifier = Modifier.height(24.dp))
        
        // Timer and Status
        Card(
            modifier = Modifier.fillMaxWidth(),
            colors = CardDefaults.cardColors(containerColor = AuraSurface),
            shape = RoundedCornerShape(20.dp)
        ) {
            Column(
                modifier = Modifier.padding(24.dp),
                horizontalAlignment = Alignment.CenterHorizontally
            ) {
                when (val state = miningState) {
                    is MiningState.Idle -> {
                        Text(
                            text = "Draw a gesture to mine!",
                            style = MaterialTheme.typography.headlineSmall,
                            color = Color.White,
                            fontWeight = FontWeight.Bold
                        )
                        Spacer(modifier = Modifier.height(8.dp))
                        Text(
                            text = "Time remaining: ${timeLeft}s",
                            style = MaterialTheme.typography.bodyLarge,
                            color = AuraPrimary,
                            fontWeight = FontWeight.SemiBold
                        )
                    }
                    is MiningState.Verifying -> {
                        CircularProgressIndicator(
                            modifier = Modifier.size(48.dp),
                            color = AuraPrimary
                        )
                        Spacer(modifier = Modifier.height(16.dp))
                        Text(
                            text = "Verifying gesture...",
                            style = MaterialTheme.typography.bodyLarge,
                            color = Color.White
                        )
                    }
                    is MiningState.Success -> {
                        Icon(
                            imageVector = Icons.Default.CheckCircle,
                            contentDescription = null,
                            tint = AuraSuccess,
                            modifier = Modifier.size(64.dp)
                        )
                        Spacer(modifier = Modifier.height(16.dp))
                        Text(
                            text = "Mining Successful!",
                            style = MaterialTheme.typography.headlineSmall,
                            color = AuraSuccess,
                            fontWeight = FontWeight.Bold
                        )
                        Spacer(modifier = Modifier.height(8.dp))
                        Text(
                            text = "+10 ANET rewarded",
                            style = MaterialTheme.typography.bodyLarge,
                            color = Color.White
                        )
                    }
                    is MiningState.Failed -> {
                        Icon(
                            imageVector = Icons.Default.Error,
                            contentDescription = null,
                            tint = AuraError,
                            modifier = Modifier.size(64.dp)
                        )
                        Spacer(modifier = Modifier.height(16.dp))
                        Text(
                            text = "Verification Failed",
                            style = MaterialTheme.typography.headlineSmall,
                            color = AuraError,
                            fontWeight = FontWeight.Bold
                        )
                        Spacer(modifier = Modifier.height(8.dp))
                        Text(
                            text = state.reason,
                            style = MaterialTheme.typography.bodyMedium,
                            color = Color.White.copy(alpha = 0.7f)
                        )
                    }
                }
            }
        }
        
        Spacer(modifier = Modifier.height(24.dp))
        
        // Drawing Area
        Card(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f),
            colors = CardDefaults.cardColors(containerColor = AuraSurface),
            shape = RoundedCornerShape(20.dp)
        ) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .pointerInput(Unit) {
                        detectDragGestures(
                            onDragStart = { 
                                isDrawing = true
                                trajectoryPoints.clear()
                            },
                            onDrag = { change, dragAmount ->
                                change.consume()
                                trajectoryPoints.add(Pair(change.position.x, change.position.y))
                            },
                            onDragEnd = {
                                isDrawing = false
                                // Submit gesture for verification
                                if (trajectoryPoints.size > 10) {
                                    submitGesture(viewModel, trajectoryPoints)
                                }
                            }
                        )
                    }
            ) {
                Canvas(modifier = Modifier.fillMaxSize()) {
                    if (trajectoryPoints.size > 1) {
                        val path = Path().apply {
                            moveTo(trajectoryPoints[0].first, trajectoryPoints[0].second)
                            for (i in 1 until trajectoryPoints.size) {
                                lineTo(trajectoryPoints[i].first, trajectoryPoints[i].second)
                            }
                        }
                        drawPath(
                            path = path,
                            color = AuraPrimary,
                            style = Stroke(width = 8.dp.toPx(), cap = StrokeCap.Round)
                        )
                    }
                }
                
                if (trajectoryPoints.isEmpty() && miningState is MiningState.Idle) {
                    Text(
                        text = "Draw any gesture here",
                        style = MaterialTheme.typography.bodyLarge,
                        color = Color.White.copy(alpha = 0.5f),
                        modifier = Modifier.align(Alignment.Center)
                    )
                }
            }
        }
        
        Spacer(modifier = Modifier.height(16.dp))
        
        // Reset button
        if (miningState !is MiningState.Idle) {
            Button(
                onClick = { 
                    timeLeft = 60
                    trajectoryPoints.clear()
                },
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(16.dp)
            ) {
                Text("Reset")
            }
        }
    }
}

private fun submitGesture(viewModel: WalletViewModel, points: List<Pair<Float, Float>>) {
    val now = System.currentTimeMillis()
    val duration = 5000L // 5 seconds simulated
    
    val gestureInput = GestureInput(
        trajectoryX = points.map { it.first },
        trajectoryY = points.map { it.second },
        accelerometerX = points.map { it.first * 0.01f },
        accelerometerY = points.map { it.second * 0.01f },
        accelerometerZ = List(points.size) { 9.8f },
        gyroscopeX = List(points.size) { 0.01f },
        gyroscopeY = List(points.size) { 0.01f },
        gyroscopeZ = List(points.size) { 0.02f },
        startTime = now - duration,
        endTime = now
    )
    
    viewModel.startGestureMining(gestureInput)
}
