//! OS keychain storage for provider credentials. Secret values are never logged.

use yc_core::{Error, Result};

/// Keychain service shared by the desktop app and CLI.
pub const KEYCHAIN_SERVICE: &str = "app.yadacall.desktop";

/// Read a provider credential, returning `None` when no entry exists.
pub fn get(provider_id: &str) -> Result<Option<String>> {
    let entry = keyring::Entry::new(KEYCHAIN_SERVICE, provider_id)
        .map_err(|_| Error::Llm("could not access the OS keychain".to_owned()))?;
    match entry.get_password() {
        Ok(secret) => Ok(Some(secret)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(_) => Err(Error::Llm(
            "could not read a provider credential from the OS keychain".to_owned(),
        )),
    }
}

/// Whether a credential is stored. Does not read it: macOS asks the user before showing a secret to
/// a program signed differently from the one that saved it, which every update without a certificate is.
#[cfg(target_os = "macos")]
pub fn exists(provider_id: &str) -> bool {
    use security_framework::item::{ItemClass, ItemSearchOptions};

    ItemSearchOptions::new()
        .class(ItemClass::generic_password())
        .service(KEYCHAIN_SERVICE)
        .account(provider_id)
        .load_attributes(true)
        .search()
        .is_ok_and(|found| !found.is_empty())
}

#[cfg(not(target_os = "macos"))]
pub fn exists(provider_id: &str) -> bool {
    get(provider_id).is_ok_and(|secret| secret.is_some())
}

/// Store or replace a provider credential in the OS keychain.
pub fn set(provider_id: &str, secret: &str) -> Result<()> {
    let entry = keyring::Entry::new(KEYCHAIN_SERVICE, provider_id)
        .map_err(|_| Error::Llm("could not access the OS keychain".to_owned()))?;
    entry.set_password(secret).map_err(|_| {
        Error::Llm("could not store a provider credential in the OS keychain".to_owned())
    })
}

/// Delete a provider credential. Missing entries are already deleted.
pub fn delete(provider_id: &str) -> Result<()> {
    let entry = keyring::Entry::new(KEYCHAIN_SERVICE, provider_id)
        .map_err(|_| Error::Llm("could not access the OS keychain".to_owned()))?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err(Error::Llm(
            "could not delete a provider credential from the OS keychain".to_owned(),
        )),
    }
}
