use anyhow::{bail, Result};

pub struct AuthenticatedCipher {
    key: Vec<u8>,
}

impl AuthenticatedCipher {
    pub fn new(key: &[u8]) -> Result<Self> {
        if key.len() < 32 {
            bail!("key must contain at least 256 bits");
        }

        Ok(Self { key: key.to_vec() })
    }

    pub fn key_len(&self) -> usize {
        self.key.len()
    }
}
