use super::{Error, Result};
use crate::config;
use crate::crypt::{encrypt_into_b64u, EncryptContent};

/// Encrypt the password with the default scheme.
/// EncryptContent : Clear content to be encrypted
pub fn encrypt_pwd(enc_content: &EncryptContent) -> Result<String>
{
    let key = &config().PWD_KEY;

    let encrypted = encrypt_into_b64u(key, enc_content)?;

    Ok(format!("#01#{encrypted}"))
}

