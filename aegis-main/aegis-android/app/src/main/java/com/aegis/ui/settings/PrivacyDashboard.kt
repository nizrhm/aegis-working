package com.aegis.ui.settings

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Block
import androidx.compose.material.icons.filled.Security
import androidx.compose.material.icons.filled.Visibility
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
 * PrivacyDashboard: The flagship "Security & Privacy" control center for Aegis.
 * Features: Frosted-glass UI for blocking, reporting, and visibility controls.
 */
@Composable
fun PrivacyDashboard() {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(Color(0xFF1A1A2E))
            .padding(24.dp)
    ) {
        Text("Privacy & Safety", color = Color.White, fontSize = 28.sp, fontWeight = FontWeight.Bold)
        Spacer(modifier = Modifier.height(32.dp))
        
        // 1. Visibility Shields
        PrivacySettingItem(
            title = "Who can see my Story?",
            currentValue = "My Contacts",
            icon = Icons.Default.Visibility
        )
        
        PrivacySettingItem(
            title = "Who can see my 'Last Seen'?",
            currentValue = "No One",
            icon = Icons.Default.Security
        )
        
        Spacer(modifier = Modifier.height(24.dp))
        Divider(color = Color.White.copy(alpha = 0.1f))
        Spacer(modifier = Modifier.height(24.dp))
        
        // 2. Blocked Management
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(16.dp))
                .background(Color.White.copy(alpha = 0.05f))
                .padding(20.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Icon(Icons.Default.Block, contentDescription = null, tint = Color(0xFFFF4D4D))
            Spacer(modifier = Modifier.width(16.dp))
            Column(modifier = Modifier.weight(1f)) {
                Text("Blocked Contacts", color = Color.White, fontWeight = FontWeight.Bold)
                Text("Manage users you've blocked", color = Color.LightGray, fontSize = 12.sp)
            }
            Text("12", color = Color.LightGray, fontWeight = FontWeight.Bold)
        }
    }
}

@Composable
fun PrivacySettingItem(title: String, currentValue: String, icon: androidx.compose.ui.graphics.vector.ImageVector) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 16.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Icon(icon, contentDescription = null, tint = Color(0xFF4ECCA3), modifier = Modifier.size(24.dp))
        Spacer(modifier = Modifier.width(16.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(title, color = Color.White, fontSize = 16.sp)
            Text(currentValue, color = Color(0xFF4ECCA3), fontSize = 14.sp)
        }
    }
}
