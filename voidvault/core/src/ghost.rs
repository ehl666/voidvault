use crate::container::VaultContainer;
use crate::crypto::decrypt_aes_gcm;
use crate::error::VaultError;
use crate::kdf::derive_entry_key;
use rand::RngCore;

impl VaultContainer {
    /// 幽灵条目自毁：输入触发短语，静默擦除对应条目的密钥材料。
    /// 即使触发短语不匹配任何条目，也返回 Ok(())，防止侧信道推断。
    pub fn ghost_trigger(&mut self, trigger_phrase: &str) -> Result<(), VaultError> {
        let mk = self.master_key.as_ref().ok_or(VaultError::NotMounted)?;
        let mut found = false;
        for entry in &mut self.index {
            let entry_key = derive_entry_key(mk, trigger_phrase, &self.header.master_salt);
            if let Some(name) = decrypt_aes_gcm(&entry_key, &entry.encrypted_name) {
                if name == trigger_phrase.as_bytes() {
                    rand::thread_rng().fill_bytes(&mut entry.encrypted_dek);
                    found = true;
                }
            }
        }
        if found {
            self.flush_index()?;
        }
        Ok(())
    }
}