//! OS 钥匙串读写。service="vibe-atlas", account="ssh-<id>"。
//! Linux 无 secret service 时会返回 Err，调用方应优雅降级。

use keyring::Entry;

const SERVICE: &str = "vibe-atlas";

fn entry_for(id: &str) -> Result<Entry, String> {
    Entry::new(SERVICE, &format!("ssh-{id}")).map_err(|e| format!("keyring entry: {e}"))
}

pub fn save_password(id: &str, password: &str) -> Result<(), String> {
    if password.is_empty() {
        return delete_password(id);
    }
    let e = entry_for(id)?;
    e.set_password(password)
        .map_err(|e| format!("keyring set: {e}"))
}

pub fn get_password(id: &str) -> Result<Option<String>, String> {
    let e = entry_for(id)?;
    match e.get_password() {
        Ok(p) => Ok(Some(p)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(format!("keyring get: {e}")),
    }
}

pub fn delete_password(id: &str) -> Result<(), String> {
    let e = entry_for(id)?;
    match e.delete_credential() {
        Ok(_) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("keyring del: {e}")),
    }
}
