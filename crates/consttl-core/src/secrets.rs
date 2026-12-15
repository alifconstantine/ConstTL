//! Secure OS-native credential storage (Windows Credential Manager, macOS Keychain,
//! Linux Secret Service) plus an in-memory implementation for automated tests.

use std::collections::HashMap;
use std::sync::Mutex;

use thiserror::Error;

const KEYRING_SERVICE: &str = "com.consttl.app";

#[derive(Debug, Error)]
pub enum SecretError {
    #[error("secure storage unavailable: {0}")]
    Backend(String),
}

pub trait SecretStore: Send + Sync {
    fn set_secret(&self, key: &str, value: &str) -> Result<(), SecretError>;
    fn get_secret(&self, key: &str) -> Result<Option<String>, SecretError>;
    fn delete_secret(&self, key: &str) -> Result<(), SecretError>;

    fn has_secret(&self, key: &str) -> Result<bool, SecretError> {
        Ok(self.get_secret(key)?.is_some_and(|v| !v.trim().is_empty()))
    }

    fn masked_preview(&self, key: &str) -> Result<Option<String>, SecretError> {
        Ok(self.get_secret(key)?.and_then(|v| mask_api_key(&v)))
    }
}

/// Mask an API key safely for UI display (never exposes raw secret material).
pub fn mask_api_key(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 8 {
        return Some("••••••••".to_string());
    }
    let prefix: String = chars[..4].iter().collect();
    let suffix: String = chars[chars.len() - 4..].iter().collect();
    Some(format!("{prefix}••••{suffix}"))
}

/// OS-native keyring backed by Windows Credential Manager / macOS Keychain / Linux Secret Service.
#[derive(Debug, Default)]
pub struct OsKeyringStore;

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
impl SecretStore for OsKeyringStore {
    fn set_secret(&self, key: &str, value: &str) -> Result<(), SecretError> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, key)
            .map_err(|e| SecretError::Backend(e.to_string()))?;
        entry
            .set_password(value.trim())
            .map_err(|e| SecretError::Backend(e.to_string()))
    }

    fn get_secret(&self, key: &str) -> Result<Option<String>, SecretError> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, key)
            .map_err(|e| SecretError::Backend(e.to_string()))?;
        match entry.get_password() {
            Ok(v) if !v.trim().is_empty() => Ok(Some(v)),
            Ok(_) | Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(SecretError::Backend(e.to_string())),
        }
    }

    fn delete_secret(&self, key: &str) -> Result<(), SecretError> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, key)
            .map_err(|e| SecretError::Backend(e.to_string()))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(SecretError::Backend(e.to_string())),
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
impl SecretStore for OsKeyringStore {
    fn set_secret(&self, _key: &str, _value: &str) -> Result<(), SecretError> {
        Err(SecretError::Backend(
            "use mobile platform secure storage bridge on iOS/Android".to_string(),
        ))
    }

    fn get_secret(&self, _key: &str) -> Result<Option<String>, SecretError> {
        Ok(None)
    }

    fn delete_secret(&self, _key: &str) -> Result<(), SecretError> {
        Ok(())
    }
}

/// Thread-safe in-memory store for automated tests and runtime mobile bridge injection.
#[derive(Debug, Default)]
pub struct InMemorySecretStore {
    map: Mutex<HashMap<String, String>>,
}

impl SecretStore for InMemorySecretStore {
    fn set_secret(&self, key: &str, value: &str) -> Result<(), SecretError> {
        let mut guard = self
            .map
            .lock()
            .map_err(|_| SecretError::Backend("lock poisoned".to_string()))?;
        guard.insert(key.to_string(), value.trim().to_string());
        Ok(())
    }

    fn get_secret(&self, key: &str) -> Result<Option<String>, SecretError> {
        let guard = self
            .map
            .lock()
            .map_err(|_| SecretError::Backend("lock poisoned".to_string()))?;
        Ok(guard.get(key).cloned().filter(|v| !v.is_empty()))
    }

    fn delete_secret(&self, key: &str) -> Result<(), SecretError> {
        let mut guard = self
            .map
            .lock()
            .map_err(|_| SecretError::Backend("lock poisoned".to_string()))?;
        guard.remove(key);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_api_keys_safely() {
        assert_eq!(mask_api_key(""), None);
        assert_eq!(mask_api_key("short"), Some("••••••••".to_string()));
        assert_eq!(
            mask_api_key("sk-proj-1234567890abcd"),
            Some("sk-p••••abcd".to_string())
        );
    }

    #[test]
    fn in_memory_store_round_trip() {
        let store = InMemorySecretStore::default();
        assert!(!store.has_secret("openai").unwrap());
        store.set_secret("openai", "sk-test-9999").unwrap();
        assert!(store.has_secret("openai").unwrap());
        assert_eq!(
            store.masked_preview("openai").unwrap(),
            Some("sk-t••••9999".to_string())
        );
        store.delete_secret("openai").unwrap();
        assert!(!store.has_secret("openai").unwrap());
    }
}
