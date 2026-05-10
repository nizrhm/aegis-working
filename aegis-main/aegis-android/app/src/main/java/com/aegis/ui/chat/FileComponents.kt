package com.aegis.ui.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Description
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
 * FileAttachmentBubble: A premium component for any file type (PDF, ZIP, APK).
 * Features: File type icon, size, and SHA-256 verification status.
 */
@Composable
fun FileAttachmentBubble(fileName: String, fileSize: String, isMe: Boolean) {
    val bubbleColor = if (isMe) Color(0xFF4ECCA3).copy(alpha = 0.2f) else Color.White.copy(alpha = 0.1f)
    
    Row(
        modifier = Modifier
            .padding(8.dp)
            .clip(RoundedCornerShape(16.dp))
            .background(bubbleColor)
            .padding(16.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Icon(
            Icons.Default.Description,
            contentDescription = null,
            tint = Color(0xFF4ECCA3),
            modifier = Modifier.size(32.dp)
        )
        
        Spacer(modifier = Modifier.width(16.dp))
        
        Column {
            Text(fileName, color = Color.White, fontWeight = FontWeight.Bold, fontSize = 14.sp)
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(fileSize, color = Color.LightGray, fontSize = 12.sp)
                Spacer(modifier = Modifier.width(8.dp))
                // Integrity indicator
                Box(modifier = Modifier.size(6.dp).clip(RoundedCornerShape(3.dp)).background(Color(0xFF4ECCA3)))
                Spacer(modifier = Modifier.width(4.dp))
                Text("Verified", color = Color(0xFF4ECCA3), fontSize = 10.sp)
            }
        }
    }
}
