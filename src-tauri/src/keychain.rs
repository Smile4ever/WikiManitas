//! The keychain of the operating system, where passwords and keys are.
// Android and Linux have a store of their own for `keyring_core`, which has the same functions as `keyring`.
#[cfg(any(target_os = "android", target_os = "linux"))]
use keyring_core as keyring;

pub(crate) use keyring::Error;
use keyring::{Entry, Result};

const SERVICE: &str = "wikimanitas";

/// The place of one password or key. On Android `run` chose the store, encrypted with a key that never leaves the device.
#[cfg(not(target_os = "linux"))]
pub(crate) fn entry(name: &str) -> Result<Entry> {
    Entry::new(SERVICE, name)
}
/// With a new connection each time: the app also starts without a keychain, and one that starts later or again just works.
#[cfg(target_os = "linux")]
pub(crate) fn entry(name: &str) -> Result<Entry> {
    let store: std::sync::Arc<keyring::CredentialStore> =
        dbus_secret_service_keyring_store::Store::new()?;
    Entry::new_in_store(&store, SERVICE, name)
}
