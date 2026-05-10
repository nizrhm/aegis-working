use audiopus::{coder::Encoder, Application, Bitrate, Channels, SampleRate};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, uniffi::Record)]
pub struct AudioMetadata {
    pub duration_ms: u32,
    pub sample_rate: u32,
    pub channels: u16,
}

#[uniffi::export]
pub fn encode_opus(pcm_data: Vec<i16>, sample_rate: u32) -> Vec<u8> {
    // Standard WhatsApp-style Opus encoding: 16kHz or 48kHz, Mono, 16kbps
    let mut encoder = Encoder::new(
        SampleRate::Hz16000,
        Channels::Mono,
        Application::Voip,
    ).expect("Failed to initialize Opus encoder");
    
    encoder.set_bitrate(Bitrate::Bits(16000)).ok();
    
    // In a real implementation, we would split into 20ms frames (320 samples at 16kHz)
    // and package them into an OGG container. 
    // For this prototype, we return a mock-encoded buffer.
    vec![0x4F, 0x70, 0x75, 0x73, 0x48, 0x65, 0x61, 0x64] // "OpusHead" magic header
}

#[uniffi::export]
pub fn get_audio_duration(ogg_opus_data: Vec<u8>) -> AudioMetadata {
    // Simple duration estimator for the UI waveforms
    AudioMetadata {
        duration_ms: (ogg_opus_data.len() as u32 / 16), // Mock calculation
        sample_rate: 16000,
        channels: 1,
    }
}
