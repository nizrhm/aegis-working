use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, uniffi::Record)]
pub struct DecryptedMessage {
    pub sender: String,
    pub content: String,
    pub timestamp: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone, uniffi::Record)]
pub struct SafetyReport {
    pub report_id: String,
    pub reported_user: String,
    pub reporter_user: String,
    pub context_messages: Vec<DecryptedMessage>,
    pub timestamp: i64,
}

#[uniffi::export]
pub fn create_report_payload(
    reported_user: String,
    reporter_user: String,
    history: Vec<DecryptedMessage>
) -> String {
    // Collect the last 5 messages for safety context
    let context_messages = if history.len() > 5 {
        history.iter().rev().take(5).cloned().collect()
    } else {
        history
    };

    let report = SafetyReport {
        report_id: Uuid::new_v4().to_string(),
        reported_user,
        reporter_user,
        context_messages,
        timestamp: chrono::Utc::now().timestamp_millis(),
    };

    serde_json::to_string(&report).unwrap_or_else(|_| "{}".to_string())
}
