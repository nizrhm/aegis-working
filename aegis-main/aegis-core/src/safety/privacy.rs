use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, uniffi::Enum)]
pub enum PrivacyLevel {
    Everyone,
    Contacts,
    None,
}

#[derive(Debug, Serialize, Deserialize, Clone, uniffi::Record)]
pub struct PrivacySettings {
    pub last_seen: PrivacyLevel,
    pub status: PrivacyLevel,
    pub read_receipts: bool,
}

#[uniffi::export]
pub fn can_show_presence(
    settings: PrivacySettings,
    is_friend: bool
) -> bool {
    match settings.last_seen {
        PrivacyLevel::Everyone => true,
        PrivacyLevel::Contacts => is_friend,
        PrivacyLevel::None => false,
    }
}

#[uniffi::export]
pub fn can_show_story(
    settings: PrivacySettings,
    is_friend: bool
) -> bool {
    match settings.status {
        PrivacyLevel::Everyone => true,
        PrivacyLevel::Contacts => is_friend,
        PrivacyLevel::None => false,
    }
}
