use argon2::{Argon2, Algorithm, Params, Version};
use hkdf::Hkdf;
use rand::RngCore;
use sha2::Sha256;
use zeroize::Zeroizing;

const ARGON2_MEMORY: u32 = 1_048_576;
const ARGON2_ITERATIONS: u32 = 10;
const ARGON2_PARALLELISM: u32 = 4;

pub fn derive_master_key(
    password: &[u8],
    salt: &[u8],
    secret: Option<&[u8]>,
) -> Result<Zeroizing<[u8; 32]>, argon2::Error> {
    let mut output = Zeroizing::new([0u8; 32]);
    let params = Params::new(ARGON2_MEMORY, ARGON2_ITERATIONS, ARGON2_PARALLELISM, Some(32))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    argon2.hash_password_into(password, salt, output.as_mut())?;
    Ok(output)
}

pub fn derive_entry_key(master_key: &[u8], entry_id: &str, salt: &[u8]) -> Zeroizing<[u8; 32]> {
    let hkdf = Hkdf::<Sha256>::new(Some(salt), master_key);
    let mut okm = Zeroizing::new([0u8; 32]);
    hkdf.expand(entry_id.as_bytes(), okm.as_mut()).unwrap();
    okm
}

pub fn generate_dek() -> Zeroizing<[u8; 32]> {
    let mut key = Zeroizing::new([0u8; 32]);
    rand::thread_rng().fill_bytes(key.as_mut());
    key
}