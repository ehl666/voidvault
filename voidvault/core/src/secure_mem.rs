use shrouded::{ShroudedBytes, ShroudedString};
use zeroize::Zeroize;

#[derive(Clone)]
pub struct SecureBuffer(ShroudedBytes);

impl SecureBuffer {
    pub fn from_bytes(data: &mut [u8]) -> Self {
        Self(ShroudedBytes::from_slice(data).unwrap())
    }

    pub fn expose<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&[u8]) -> R,
    {
        self.0.expose(f)
    }

    pub fn new(size: usize) -> Self {
        Self(ShroudedBytes::new(size).unwrap())
    }
}

#[derive(Clone)]
pub struct SecureString(ShroudedString);

impl SecureString {
    pub fn from_string(s: &mut String) -> Self {
        let bytes = s.as_bytes().to_vec();
        let result = Self(
            ShroudedString::new(String::from_utf8_lossy(&bytes).to_string()).unwrap(),
        );
        s.zeroize();
        result
    }

    pub fn expose<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&str) -> R,
    {
        self.0.expose(f)
    }
}