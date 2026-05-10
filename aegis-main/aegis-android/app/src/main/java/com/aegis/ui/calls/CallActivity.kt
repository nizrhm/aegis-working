package com.aegis.ui.calls

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CallEnd
import androidx.compose.material.icons.filled.Mic
import androidx.compose.material.icons.filled.MicOff
import androidx.compose.material.icons.filled.Shield
import androidx.compose.material.icons.filled.Videocam
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/**
 * CallActivity: The flagship immersive calling experience for Aegis.
 * Features: Post-Quantum security badge, glassmorphic controls, and immersive layout.
 */
class CallActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            AegisTheme {
                CallScreen("Alice", isIncoming = false)
            }
        }
    }
}

@Composable
fun CallScreen(contactName: String, isIncoming: Boolean) {
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(
                Brush.verticalGradient(
                    colors = listOf(Color(0xFF1A1A2E), Color(0xFF16213E))
                )
            )
    ) {
        // High-end Background Blur
        Box(modifier = Modifier.fillMaxSize().blur(80.dp).background(Color.White.copy(alpha = 0.05f)))
        
        Column(
            modifier = Modifier.fillMaxSize().padding(horizontal = 24.dp, vertical = 64.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.SpaceBetween
        ) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                // Security Badge
                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(20.dp))
                        .background(Color(0xFF4ECCA3).copy(alpha = 0.1f))
                        .padding(horizontal = 12.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Icon(Icons.Default.Shield, contentDescription = null, tint = Color(0xFF4ECCA3), modifier = Modifier.size(16.dp))
                    Spacer(modifier = Modifier.width(6.dp))
                    Text("Quantum-Secure", color = Color(0xFF4ECCA3), fontSize = 12.sp, fontWeight = FontWeight.Bold)
                }
                
                Spacer(modifier = Modifier.height(32.dp))
                
                // Contact Avatar Container
                Box(
                    modifier = Modifier.size(160.dp).clip(CircleShape).background(Color.Gray.copy(alpha = 0.3f)),
                    contentAlignment = Alignment.Center
                ) {
                    Text(contactName.take(1), color = Color.White, fontSize = 64.sp, fontWeight = FontWeight.Bold)
                }
                
                Spacer(modifier = Modifier.height(24.dp))
                
                Text(contactName, color = Color.White, fontSize = 32.sp, fontWeight = FontWeight.Bold)
                Text(if (isIncoming) "Incoming Aegis Call..." else "Encrypting Call...", color = Color.LightGray, fontSize = 16.sp)
            }

            // Call Controls (Glassmorphic)
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(32.dp))
                    .background(Color.White.copy(alpha = 0.05f))
                    .padding(vertical = 24.dp),
                horizontalArrangement = Arrangement.SpaceEvenly,
                verticalAlignment = Alignment.CenterVertically
            ) {
                IconButton(onClick = { /* Toggle Mic */ }) {
                    Icon(Icons.Default.Mic, contentDescription = null, tint = Color.White)
                }
                
                // End Call Button
                FloatingActionButton(
                    onClick = { /* End Session */ },
                    containerColor = Color(0xFFFF4D4D),
                    shape = CircleShape,
                    modifier = Modifier.size(72.dp)
                ) {
                    Icon(Icons.Default.CallEnd, contentDescription = null, tint = Color.White, modifier = Modifier.size(32.dp))
                }
                
                IconButton(onClick = { /* Toggle Video */ }) {
                    Icon(Icons.Default.Videocam, contentDescription = null, tint = Color.White)
                }
            }
        }
    }
}

@Composable
fun AegisTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = darkColorScheme(primary = Color(0xFF4ECCA3), background = Color(0xFF1A1A2E)),
        content = content
    )
}
