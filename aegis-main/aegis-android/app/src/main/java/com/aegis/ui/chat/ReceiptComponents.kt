package com.aegis.ui.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.DoneAll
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
 * MessageReadReceipt: Visual indicators (Double ticks) for Aegis.
 */
@Composable
fun MessageReadReceipt(status: String) { // "SENT", "DELIVERED", "READ"
    Row(verticalAlignment = Alignment.CenterVertically) {
        when (status) {
            "SENT" -> Icon(Icons.Default.Check, contentDescription = null, tint = Color.Gray, modifier = Modifier.size(14.dp))
            "DELIVERED" -> Icon(Icons.Default.DoneAll, contentDescription = null, tint = Color.Gray, modifier = Modifier.size(14.dp))
            "READ" -> Icon(Icons.Default.DoneAll, contentDescription = null, tint = Color(0xFF4ECCA3), modifier = Modifier.size(14.dp))
        }
    }
}

/**
 * EditBadge: A subtle indicator for edited messages (WhatsApp Parity).
 */
@Composable
fun EditBadge() {
    Text(
        "edited",
        fontSize = 10.sp,
        color = Color.LightGray.copy(alpha = 0.7f),
        modifier = Modifier.padding(start = 4.dp)
    )
}
