//! API Key vault: OS keyring preferred, AES-GCM file fallback (machine-bound).
//! Never log secret material.

use crate::error::{AppError, AppResult};
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use rand::Rng;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

const SERVICE: &str = "xfai-chat-agent";
const PREFIX_KR: &str = "kr:";
const PREFIX_FILE: &str = "file:";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultBackendKind {
    Keyring,
    FileAes,
}

pub struct Vault {
    data_dir: PathBuf,
}

impl Vault {
    pub fn new(app_data_dir: PathBuf) -> AppResult<Self> {
        let data_dir = app_data_dir.join("vault");
        std::fs::create_dir_all(&data_dir).map_err(AppError::from)?;
        Ok(Self { data_dir })
    }

    /// Store secret; returns vault_ref (no secret content).
    pub fn store(&self, secret: &str) -> AppResult<(String, VaultBackendKind)> {
        if secret.is_empty() {
            return Err(AppError::validation("API key must not be empty"));
        }
        let id = uuid::Uuid::new_v4().to_string();
        match try_keyring_set(&id, secret) {
            Ok(()) => Ok((format!("{PREFIX_KR}{id}"), VaultBackendKind::Keyring)),
            Err(_) => {
                self.file_set(&id, secret)?;
                Ok((format!("{PREFIX_FILE}{id}"), VaultBackendKind::FileAes))
            }
        }
    }

    /// Load secret by vault_ref. Caller must zeroize when done.
    pub fn load(&self, vault_ref: &str) -> AppResult<Zeroizing<String>> {
        if let Some(id) = vault_ref.strip_prefix(PREFIX_KR) {
            return try_keyring_get(id).map(Zeroizing::new);
        }
        if let Some(id) = vault_ref.strip_prefix(PREFIX_FILE) {
            return self.file_get(id);
        }
        Err(AppError::vault("unknown vault_ref format"))
    }

    pub fn delete(&self, vault_ref: &str) -> AppResult<()> {
        if let Some(id) = vault_ref.strip_prefix(PREFIX_KR) {
            let _ = try_keyring_delete(id);
            return Ok(());
        }
        if let Some(id) = vault_ref.strip_prefix(PREFIX_FILE) {
            let path = self.entry_path(id);
            if path.exists() {
                std::fs::remove_file(&path).map_err(AppError::from)?;
            }
            return Ok(());
        }
        Err(AppError::vault("unknown vault_ref format"))
    }
}

/// Mask for UI — last up to 4 chars; never the full key.
pub fn key_hint(secret: &str) -> String {
    let chars: Vec<char> = secret.chars().collect();
    if chars.is_empty() {
        return String::new();
    }
    let n = chars.len().min(4);
    let tail: String = chars[chars.len() - n..].iter().collect();
    format!("…{tail}")
}

fn try_keyring_set(id: &str, secret: &str) -> AppResult<()> {
    let entry = keyring::Entry::new(SERVICE, id)
        .map_err(|e| AppError::vault(format!("keyring entry: {e}")))?;
    entry
        .set_password(secret)
        .map_err(|e| AppError::vault(format!("keyring set failed: {e}")))
}

fn try_keyring_get(id: &str) -> AppResult<String> {
    let entry = keyring::Entry::new(SERVICE, id)
        .map_err(|e| AppError::vault(format!("keyring entry: {e}")))?;
    entry
        .get_password()
        .map_err(|e| AppError::vault(format!("keyring get failed: {e}")))
}

fn try_keyring_delete(id: &str) -> AppResult<()> {
    let entry = keyring::Entry::new(SERVICE, id)
        .map_err(|e| AppError::vault(format!("keyring entry: {e}")))?;
    entry
        .delete_credential()
        .map_err(|e| AppError::vault(format!("keyring delete failed: {e}")))
}

impl Vault {
    fn entry_path(&self, id: &str) -> PathBuf {
        self.data_dir.join(format!("{id}.bin"))
    }

    fn file_set(&self, id: &str, secret: &str) -> AppResult<()> {
        let key_bytes = machine_bound_key();
        let key = Key::<Aes256Gcm>::try_from(&key_bytes[..])
            .map_err(|_| AppError::vault("invalid key length"))?;
        let cipher = Aes256Gcm::new(&key);
        let mut nonce_bytes = [0u8; 12];
        rand::rng().fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::try_from(&nonce_bytes[..])
            .map_err(|_| AppError::vault("invalid nonce length"))?;
        let ciphertext = cipher
            .encrypt(&nonce, secret.as_bytes())
            .map_err(|_| AppError::vault("encrypt failed"))?;
        let mut out = Vec::with_capacity(12 + ciphertext.len());
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ciphertext);
        let path = self.entry_path(id);
        write_atomic(&path, &out)?;
        Ok(())
    }

    fn file_get(&self, id: &str) -> AppResult<Zeroizing<String>> {
        let path = self.entry_path(id);
        let bytes = std::fs::read(&path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                AppError::vault("secret not found in file vault")
            } else {
                AppError::from(e)
            }
        })?;
        if bytes.len() < 13 {
            return Err(AppError::vault("corrupt vault entry"));
        }
        let (nonce_bytes, ciphertext) = bytes.split_at(12);
        let key_bytes = machine_bound_key();
        let key = Key::<Aes256Gcm>::try_from(key_bytes.as_slice())
            .map_err(|_| AppError::vault("invalid key length"))?;
        let cipher = Aes256Gcm::new(&key);
        let nonce = Nonce::try_from(nonce_bytes)
            .map_err(|_| AppError::vault("invalid nonce length"))?;
        let plain = cipher
            .decrypt(&nonce, ciphertext)
            .map_err(|_| AppError::vault("decrypt failed"))?;
        let s = String::from_utf8(plain).map_err(|_| AppError::vault("secret not utf-8"))?;
        Ok(Zeroizing::new(s))
    }
}

fn machine_bound_key() -> [u8; 32] {
    let host = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "unknown-host".into());
    let user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "unknown-user".into());
    let mut hasher = Sha256::new();
    hasher.update(b"xfai-chat-agent-vault-v1");
    hasher.update(host.as_bytes());
    hasher.update(b"|");
    hasher.update(user.as_bytes());
    let dig = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&dig);
    key
}

fn write_atomic(path: &Path, data: &[u8]) -> AppResult<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, data).map_err(AppError::from)?;
    std::fs::rename(&tmp, path).map_err(AppError::from)?;
    Ok(())
}
