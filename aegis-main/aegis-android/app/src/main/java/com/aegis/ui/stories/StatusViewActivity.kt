package com.aegis.ui.stories

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil.compose.AsyncImage

/**
 * StatusViewActivity: Immersive full-screen Story viewer.
 * Features: High-speed segment progress bar and premium immersive media display.
 */
class StatusViewActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            AegisTheme {
                StoryViewerScreen(
                    userName = "John Doe",
                    mediaUrl = "https://example.com/story.jpg"
                )
            }
        }
    }
}

@Composable
fun StoryViewerScreen(userName: String, mediaUrl: String) {
    Box(modifier = Modifier.fillMaxSize().background(Color.Black)) {
        // Full Screen Media
        AsyncImage(
            model = mediaUrl,
            contentDescription = null,
            modifier = Modifier.fillMaxSize(),
            contentScale = ContentScale.Crop
        )

        // Progress Bar Segments (Like Instagram/WhatsApp)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(top = 16.dp, start = 8.dp, end = 8.dp)
                .height(4.dp),
            horizontalArrangement = Arrangement.spacedBy(4.dp)
        ) {
            Box(modifier = Modifier.weight(1f).clip(RoundedCornerShape(2.dp)).background(Color.White))
            Box(modifier = Modifier.weight(1f).clip(RoundedCornerShape(2.dp)).background(Color.White.copy(alpha = 0.3f)))
        }

        // User Info Overlay
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(top = 32.dp, start = 16.dp, end = 16.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Box(modifier = Modifier.size(40.dp).background(Color.Gray, RoundedCornerShape(20.dp)))
            Spacer(modifier = Modifier.width(12.dp))
            Column {
                Text(userName, color = Color.White, fontWeight = FontWeight.Bold, fontSize = 16.sp)
                Text("Just now", color = Color.LightGray, fontSize = 12.sp)
            }
        }
    }
}

@Composable
fun AegisTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = darkColorScheme(
            primary = Color(0xFF4ECCA3),
            background = Color(0xFF1A1A2E)
        ),
        content = content
    )
}
