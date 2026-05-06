use crate::crypto::{decrypt_aes_gcm, encrypt_aes_gcm};
use crate::error::VaultError;
use crate::index::IndexEntry;
use crate::kdf::{derive_entry_key, derive_master_key, generate_dek};
use crate::secure_mem::SecureBuffer;
use bytemuck::{Pod, Zeroable};
use rand::RngCore;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct FileHeader {
    pub magic: [u8; 4],       // b"VDVB"
    pub version: u16,         // 0x0100
    pub algorithm: u16,       // 0x01
    pub master_salt: [u8; 32],
    pub argon2_time: u32,
    pub argon2_memory: u32,
    pub argon2_parallelism: u32,
    pub index_offset: u64,
    pub index_len: u64,
    pub index_tag: [u8; 16],
    pub token_salt: [u8; 32], // reserved for v2.0
    pub reserved: [u8; 4068],
}

impl Default for FileHeader {
    fn default() -> Self {
        Self {
            magic: *b"VDVB",
            version: 0x0100,
            algorithm: 0x01,
            master_salt: [0u8; 32],
            argon2_time: 10,
            argon2_memory: 1_048_576,
            argon2_parallelism: 4,
            index_offset: 0x1000,
            index_len: 0,
            index_tag: [0u8; 16],
            token_salt: [0u8; 32],
            reserved: [0u8; 4068],
        }
    }
}

pub struct VaultContainer {
    pub path: PathBuf,
    pub header: FileHeader,
    pub index: Vec<IndexEntry>,
    master_key: Option<Zeroizing<[u8; 32]>>,
}

impl VaultContainer {
    pub fn create(path: &Path, password: &str, size_mb: u64) -> Result<Self, VaultError> {
        let mut file = File::create(path)?;
        let mut master_salt = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut master_salt);
        let master_key = derive_master_key(password.as_bytes(), &master_salt, None)
            .map_err(|_| VaultError::WrongPassword)?;

        let total_size = size_mb * 1024 * 1024;
        file.set_len(total_size)?;

        let mut header = FileHeader::default();
        header.master_salt = master_salt;
        file.seek(SeekFrom::Start(0))?;
        file.write_all(bytemuck::bytes_of(&header))?;

        let garbage = vec![0u8; (total_size - 0x1000) as usize];
        file.seek(SeekFrom::Start(0x1000))?;
        file.write_all(&garbage)?;

        Ok(Self {
            path: path.to_path_buf(),
            header,
            index: Vec::new(),
            master_key: Some(master_key),
        })
    }

    pub fn open(path: &str, password: &str) -> Result<Self, VaultError> {
        let mut file = File::open(path)?;
        let mut header_bytes = [0u8; std::mem::size_of::<FileHeader>()];
        file.read_exact(&mut header_bytes)?;
        let header: FileHeader = *bytemuck::from_bytes(&header_bytes);
        if &header.magic != b"VDVB" {
            return Err(VaultError::InvalidFormat);
        }
        let master_key = derive_master_key(password.as_bytes(), &header.master_salt, None)
            .map_err(|_| VaultError::WrongPassword)?;

        let mut index_data = vec![0u8; header.index_len as usize];
        file.seek(SeekFrom::Start(header.index_offset))?;
        file.read_exact(&mut index_data)?;

        let index_plain = decrypt_aes_gcm(&master_key, &index_data)
            .ok_or(VaultError::WrongPassword)?;
        let index: Vec<IndexEntry> = bincode::deserialize(&index_plain)?;

        Ok(Self {
            path: PathBuf::from(path),
            header,
            index,
            master_key: Some(master_key),
        })
    }

    pub fn add_entry(&mut self, entry_name: &str, data: &[u8]) -> Result<(), VaultError> {
        let mk = self.master_key.as_ref().ok_or(VaultError::NotMounted)?;
        let entry_key = derive_entry_key(mk, entry_name, &self.header.master_salt);
        let dek = generate_dek();

        let encrypted_name = encrypt_aes_gcm(&entry_key, entry_name.as_bytes());
        let mut enc_name_arr = [0u8; 48];
        enc_name_arr[..encrypted_name.len()].copy_from_slice(&encrypted_name);

        let encrypted_dek = encrypt_aes_gcm(&entry_key, &dek);
        let mut enc_dek_arr = [0u8; 48];
        enc_dek_arr[..encrypted_dek.len()].copy_from_slice(&encrypted_dek);

        let encrypted_data = encrypt_aes_gcm(&dek, data);

        let data_offset = 0x1000
            + (self.index.len() as u64 * std::mem::size_of::<IndexEntry>() as u64)
            + self.index.iter().map(|e| e.data_length).sum::<u64>();

        let mut file = OpenOptions::new().write(true).open(&self.path)?;
        file.seek(SeekFrom::Start(data_offset))?;
        file.write_all(&encrypted_data)?;

        let mut padding = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut padding);

        self.index.push(IndexEntry {
            encrypted_name: enc_name_arr,
            encrypted_dek: enc_dek_arr,
            data_offset,
            data_length: encrypted_data.len() as u64,
            padding,
        });

        self.flush_index()?;
        Ok(())
    }

    pub fn get_entry(&self, entry_name: &str) -> Option<SecureBuffer> {
        let mk = self.master_key.as_ref()?;
        for entry in &self.index {
            let entry_key = derive_entry_key(mk, entry_name, &self.header.master_salt);
            if let Some(decrypted_name) = decrypt_aes_gcm(&entry_key, &entry.encrypted_name) {
                if decrypted_name == entry_name.as_bytes() {
                    if let Some(dek) = decrypt_aes_gcm(&entry_key, &entry.encrypted_dek) {
                        let dek_arr: [u8; 32] = dek.try_into().ok()?;
                        let mut file = File::open(&self.path).ok()?;
                        file.seek(SeekFrom::Start(entry.data_offset)).ok()?;
                        let mut encrypted_data = vec![0u8; entry.data_length as usize];
                        file.read_exact(&mut encrypted_data).ok()?;
                        let plaintext = decrypt_aes_gcm(&dek_arr, &encrypted_data)?;
                        return Some(SecureBuffer::from_bytes(&mut plaintext.clone()));
                    }
                }
            }
        }
        None
    }

    fn flush_index(&mut self) -> Result<(), VaultError> {
        let mk = self.master_key.as_ref().unwrap();
        let index_data = bincode::serialize(&self.index)?;
        let encrypted_index = encrypt_aes_gcm(mk, &index_data);

        let mut file = OpenOptions::new().write(true).open(&self.path)?;
        file.seek(SeekFrom::Start(self.header.index_offset))?;
        file.write_all(&encrypted_index)?;

        self.header.index_len = encrypted_index.len() as u64;
        self.header.index_tag[..16]
            .copy_from_slice(&encrypted_index[encrypted_index.len() - 16..]);

        file.seek(SeekFrom::Start(0))?;
        file.write_all(bytemuck::bytes_of(&self.header))?;
        Ok(())
    }
}