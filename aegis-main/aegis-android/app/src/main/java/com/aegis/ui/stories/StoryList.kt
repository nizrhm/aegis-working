package com.aegis.ui.stories

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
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
 * StoryItem: A premium circle-based story preview with a glowing status border.
 */
@Composable
fun StoryItem(userName: String, isUnread: Boolean) {
    val borderColor = if (isUnread) Color(0xFF4ECCA3) else Color.Gray

    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        modifier = Modifier.padding(horizontal = 12.dp)
    ) {
        Box(
            modifier = Modifier
                .size(72.dp)
                .clip(CircleShape)
                .border(BorderStroke(2.dp, borderColor), CircleShape)
                .padding(4.dp) // Space between border and image
                .clip(CircleShape)
                .background(Color.Gray),
            contentAlignment = Alignment.Center
        ) {
            // This would normally be the user's profile image
            Text(userName.take(1), color = Color.White, fontSize = 24.sp, fontWeight = FontWeight.Bold)
        }
        Spacer(modifier = Modifier.height(8.dp))
        Text(
            userName,
            color = Color.White,
            fontSize = 12.sp,
            fontWeight = FontWeight.Medium
        )
    }
}

/**
 * StoryRow: The horizontal scrollable list of stories for the Home screen.
 */
@Composable
fun StoryRow() {
    val dummyStories = listOf("Alice", "Bob", "Charlie", "Dave")
    
    LazyRow(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 16.dp),
        contentPadding = PaddingValues(horizontal = 16.dp)
    ) {
        items(dummyStories) { name ->
            StoryItem(userName = name, isUnread = name == "Alice" || name == "Charlie")
        }
    }
}
