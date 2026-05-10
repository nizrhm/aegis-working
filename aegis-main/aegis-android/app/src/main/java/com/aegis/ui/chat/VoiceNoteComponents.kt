package com.aegis.ui.chat

import androidx.compose.animation.*
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Mic
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/**
 * VoiceNoteBubble: A premium, translucent audio message component.
 * Features: Playback controls and simulated rhythmic waveform.
 */
@Composable
fun VoiceNoteBubble(duration: String, isMe: Boolean) {
    val bubbleColor = if (isMe) Color(0xFF4ECCA3).copy(alpha = 0.2f) else Color.White.copy(alpha = 0.1f)
    
    Row(
        modifier = Modifier
            .padding(8.dp)
            .clip(RoundedCornerShape(16.dp))
            .background(bubbleColor)
            .padding(12.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        IconButton(
            onClick = { /* Start Opus Playback via Rust Core */ },
            modifier = Modifier.size(40.dp).background(Color.White.copy(alpha = 0.2f), CircleShape)
        ) {
            Icon(Icons.Filled.PlayArrow, contentDescription = null, tint = Color.White)
        }
        
        Spacer(modifier = Modifier.width(12.dp))
        
        // Rhythmic Waveform Simulation
        Row(
            modifier = Modifier.weight(1f),
            horizontalArrangement = Arrangement.spacedBy(2.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            repeat(15) { index ->
                val height = (10..30).random().dp
                Box(
                    modifier = Modifier
                        .width(2.dp)
                        .height(height)
                        .background(Color.White.copy(alpha = 0.5f))
                )
            }
        }
        
        Spacer(modifier = Modifier.width(12.dp))
        
        Text(duration, fontSize = 12.sp, color = Color.LightGray)
    }
}

/**
 * VoiceRecordButton: The "Hold-to-Record" interaction for Aegis.
 */
@Composable
fun VoiceRecordButton(onRecordStart: () -> Unit, onRecordEnd: () -> Unit) {
    var isRecording by remember { mutableStateOf(false) }
    
    Box(
        modifier = Modifier
            .size(56.dp)
            .clip(CircleShape)
            .background(if (isRecording) Color(0xFFFF4D4D) else Color(0xFF4ECCA3))
            .padding(12.dp),
        contentAlignment = Alignment.Center
    ) {
        Icon(Icons.Filled.Mic, contentDescription = null, tint = Color.White)
    }
}
