use scylla::{Session, SessionBuilder};
use scylla::frame::response::result::CqlValue;
use std::sync::Arc;
use uuid::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct StoryMetadata {
    pub id: String,
    pub user_id: String,
    pub media_url: String,
    pub created_at: i64,
}

pub struct ScyllaStorage {
    session: Option<Arc<Session>>,
}

impl ScyllaStorage {
    pub async fn new(uri: &str) -> Self {
        // ScyllaDB is optional — if it's not available, stories are disabled
        match SessionBuilder::new()
            .known_node(uri)
            .build()
            .await
        {
            Ok(s) => {
                tracing::info!("Connected to ScyllaDB at {}", uri);
                let storage = Self { session: Some(Arc::new(s)) };
                storage.init_schema().await;
                storage
            }
            Err(e) => {
                tracing::warn!("ScyllaDB not available ({}). Stories disabled.", e);
                Self { session: None }
            }
        }
    }

    async fn init_schema(&self) {
        let Some(session) = &self.session else { return };

        let _ = session.query(
            "CREATE KEYSPACE IF NOT EXISTS aegis WITH REPLICATION = {'class': 'SimpleStrategy', 'replication_factor': 1}",
            ()
        ).await;

        let _ = session.query(
            "CREATE TABLE IF NOT EXISTS aegis.stories (
                user_id text,
                id uuid,
                media_url text,
                created_at bigint,
                PRIMARY KEY (user_id, id)
             ) WITH default_time_to_live = 86400",
            ()
        ).await;
    }

    pub async fn add_story(&self, user_id: &str, media_url: &str) {
        let Some(session) = &self.session else { return };

        let id = Uuid::new_v4();
        let timestamp = chrono::Utc::now().timestamp_millis();
        
        let _ = session.query(
            "INSERT INTO aegis.stories (user_id, id, media_url, created_at) VALUES (?, ?, ?, ?)",
            (user_id, id, media_url, timestamp)
        ).await;
    }

    pub async fn get_user_stories(&self, user_id: &str) -> Vec<StoryMetadata> {
        let Some(session) = &self.session else { return Vec::new() };

        let result = match session.query(
            "SELECT id, user_id, media_url, created_at FROM aegis.stories WHERE user_id = ?",
            (user_id,)
        ).await {
            Ok(r) => r,
            Err(_) => return Vec::new(),
        };

        if let Some(rows) = result.rows {
            rows.into_iter()
                .filter_map(|row| {
                    let id = match row.columns.get(0)? {
                        Some(CqlValue::Uuid(u)) => u.to_string(),
                        _ => return None,
                    };
                    let user_id = match row.columns.get(1)? {
                        Some(CqlValue::Text(s)) => s.clone(),
                        _ => return None,
                    };
                    let media_url = match row.columns.get(2)? {
                        Some(CqlValue::Text(s)) => s.clone(),
                        _ => return None,
                    };
                    let created_at = match row.columns.get(3)? {
                        Some(CqlValue::BigInt(i)) => *i,
                        _ => return None,
                    };
                    Some(StoryMetadata { id, user_id, media_url, created_at })
                })
                .collect()
        } else {
            Vec::new()
        }
    }
}
