use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, uniffi::Record)]
pub struct CallSignal {
    pub call_id: String,
    pub sender: String,
    pub signal_type: String, // "OFFER", "ANSWER", "ICE_CANDIDATE"
    pub payload: String,     // SDP or ICE candidate JSON
}

#[derive(Debug, Serialize, Deserialize, Clone, uniffi::Record)]
pub struct CallSession {
    pub call_id: String,
    pub remote_peer: String,
    pub is_outgoing: bool,
}

#[uniffi::export]
pub fn start_call(remote_peer: String) -> CallSession {
    // Generate a unique ID for the quantum-safe session
    let call_id = format!("call_{}_{}", 
        remote_peer, 
        &uuid::Uuid::new_v4().to_string()[..8]
    );

    CallSession {
        call_id,
        remote_peer,
        is_outgoing: true,
    }
}

#[uniffi::export]
pub fn create_call_signal(
    session: CallSession,
    signal_type: String,
    payload: String
) -> String {
    let signal = CallSignal {
        call_id: session.call_id,
        sender: "me".to_string(), // In a real app, this is the user's ID
        signal_type,
        payload,
    };

    serde_json::to_string(&signal).unwrap_or_else(|_| "{}".to_string())
}
