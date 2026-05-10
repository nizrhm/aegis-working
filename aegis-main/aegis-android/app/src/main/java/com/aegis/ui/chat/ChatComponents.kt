package com.aegis.ui.chat

import androidx.compose.animation.core.*
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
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
 * TypingIndicator: A high-fidelity rhythmic animation for the Aegis Chat UI.
 */
@Composable
fun TypingIndicator(isVisible: Boolean) {
    if (!isVisible) return

    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
        modifier = Modifier.padding(start = 16.dp, top = 4.dp, bottom = 4.dp)
    ) {
        repeat(3) { index ->
            val delayedStart = index * 150
            val infiniteTransition = rememberInfiniteTransition(label = "typing")
            val scale by infiniteTransition.animateFloat(
                initialValue = 0.5f,
                targetValue = 1f,
                animationSpec = infiniteRepeatable(
                    animation = tween(600, delayMillis = delayedStart, easing = LinearEasing),
                    repeatMode = RepeatMode.Reverse
                ),
                label = "dot_scale"
            )

            Box(
                modifier = Modifier
                    .size(6.dp)
                    .clip(CircleShape)
                    .background(Color(0xFF4ECCA3).copy(alpha = scale))
            )
        }
        Spacer(modifier = Modifier.width(4.dp))
        Text(
            "typing...",
            fontSize = 12.sp,
            color = Color(0xFF4ECCA3),
            fontWeight = FontWeight.Medium
        )
    }
}

/**
 * ChatHeader: Shows the user's name and their "Online" status with a soft glow.
 */
@Composable
fun ChatHeader(userName: String, isOnline: Boolean) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(16.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Column {
            Text(userName, color = Color.White, fontWeight = FontWeight.Bold, fontSize = 20.sp)
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (isOnline) {
                    Box(
                        modifier = Modifier
                            .size(8.dp)
                            .clip(CircleShape)
                            .background(Color(0xFF4ECCA3))
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text("Online", color = Color(0xFF4ECCA3), fontSize = 12.sp)
                } else {
                    Text("Last seen recently", color = Color.Gray, fontSize = 12.sp)
                }
            }
        }
    }
}
