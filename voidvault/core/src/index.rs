use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexEntry {
    pub encrypted_name: [u8; 48], // 12 nonce + ciphertext + 16 tag
    pub encrypted_dek: [u8; 48],
    pub data_offset: u64,
    pub data_length: u64,
    pub padding: [u8; 32],
}

impl Default for IndexEntry {
    fn default() -> Self {
        Self {
            encrypted_name: [0u8; 48],
            encrypted_dek: [0u8; 48],
            data_offset: 0,
            data_length: 0,
            padding: [0u8; 32],
        }
    }
}