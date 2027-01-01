use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use data_encoding::{BASE64, Encoding, HEXLOWER, Specification};
use hkdf::Hkdf;
use sha2::Sha256;

use crate::sync::SyncError;

const KEY_BYTES: usize = 16;
const NONCE_BYTES: usize = 24;
const CHARACTERS_PER_GROUP: usize = 4;

pub struct SyncKey([u8; KEY_BYTES]);

impl SyncKey {
    pub fn random() -> Result<Self, SyncError> {
        Ok(Self(random_bytes()?))
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SyncError> {
        bytes
            .try_into()
            .map(Self)
            .map_err(|_| SyncError::RecoveryKey)
    }

    pub fn from_recovery_key(recovery_key: &str) -> Result<Self, SyncError> {
        let bytes = recovery_key_encoding()?
            .decode(recovery_key.as_bytes())
            .map_err(|_| SyncError::RecoveryKey)?;
        Self::from_bytes(&bytes)
    }

    pub fn recovery_key(&self) -> Result<String, SyncError> {
        let letters: Vec<char> = recovery_key_encoding()?.encode(&self.0).chars().collect();
        let groups: Vec<String> = letters
            .chunks(CHARACTERS_PER_GROUP)
            .map(|group| group.iter().collect())
            .collect();
        Ok(groups.join("-"))
    }

    pub const fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn access_token(&self) -> Result<String, SyncError> {
        Ok(HEXLOWER.encode(&self.derived("calepin access token")?))
    }

    pub fn encrypt(&self, bytes: &[u8]) -> Result<String, SyncError> {
        let nonce = random_bytes::<NONCE_BYTES>()?;
        let encrypted = self
            .cipher()?
            .encrypt(&XNonce::from(nonce), bytes)
            .map_err(|_| SyncError::Encryption)?;
        Ok(BASE64.encode(&[nonce.as_slice(), &encrypted].concat()))
    }

    pub fn decrypt(&self, text: &str) -> Result<Vec<u8>, SyncError> {
        let bytes = BASE64
            .decode(text.as_bytes())
            .map_err(|_| SyncError::Encryption)?;
        let (nonce, encrypted) = bytes
            .split_first_chunk::<NONCE_BYTES>()
            .ok_or(SyncError::Encryption)?;
        self.cipher()?
            .decrypt(&XNonce::from(*nonce), encrypted)
            .map_err(|_| SyncError::Encryption)
    }

    fn cipher(&self) -> Result<XChaCha20Poly1305, SyncError> {
        Ok(XChaCha20Poly1305::new(
            &self.derived("calepin encryption key")?.into(),
        ))
    }

    fn derived(&self, purpose: &str) -> Result<[u8; 32], SyncError> {
        let mut derived = [0; 32];
        Hkdf::<Sha256>::new(None, &self.0)
            .expand(purpose.as_bytes(), &mut derived)
            .map_err(|_| SyncError::Encryption)?;
        Ok(derived)
    }
}

pub fn random_bytes<const COUNT: usize>() -> Result<[u8; COUNT], SyncError> {
    let mut bytes = [0; COUNT];
    getrandom::fill(&mut bytes).map_err(|_| SyncError::Encryption)?;
    Ok(bytes)
}

fn recovery_key_encoding() -> Result<Encoding, SyncError> {
    let mut crockford_base32 = Specification::new();
    crockford_base32
        .symbols
        .push_str("0123456789ABCDEFGHJKMNPQRSTVWXYZ");
    crockford_base32
        .translate
        .from
        .push_str("abcdefghjkmnpqrstvwxyzOoIiLl");
    crockford_base32
        .translate
        .to
        .push_str("ABCDEFGHJKMNPQRSTVWXYZ001111");
    crockford_base32.ignore.push_str("- \n");
    crockford_base32
        .encoding()
        .map_err(|_| SyncError::RecoveryKey)
}
