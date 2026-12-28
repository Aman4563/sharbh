//! OS keyring secret lookup for `CUJ 1` Cloud API turns.
//!
//! Values stay inside the caller. Errors never echo the secret.

use std::process::{Command, Stdio};

const MAX_SEGMENT: usize = 128;
const MAX_SECRET: usize = 64 * 1024;

fn valid_segment(raw: &str) -> bool {
    !raw.is_empty()
        && raw.len() <= MAX_SEGMENT
        && raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/'))
        && !raw.contains("..")
}

/// Parses `keychain://service/account` and `keychain:service/account` forms.
pub fn parse_os_keyring_ref(raw: &str) -> Option<(String, String)> {
    let trimmed = raw.trim();
    let rest = trimmed
        .strip_prefix("keychain://")
        .or_else(|| trimmed.strip_prefix("keychain:"))
        .or_else(|| trimmed.strip_prefix("secret-service://"))
        .or_else(|| trimmed.strip_prefix("secret-service:"))
        .or_else(|| trimmed.strip_prefix("dpapi://"))
        .or_else(|| trimmed.strip_prefix("dpapi:"))?;
    let (service, account) = rest.split_once('/')?;
    if !valid_segment(service) || !valid_segment(account) {
        return None;
    }
    Some((service.to_owned(), account.to_owned()))
}

fn read_command_secret(bin: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let secret = String::from_utf8(out.stdout).ok()?;
    let secret = secret.trim().to_owned();
    if secret.is_empty() || secret.len() > MAX_SECRET || secret.chars().any(|c| c.is_control()) {
        return None;
    }
    Some(secret)
}

/// Reads one OS keyring secret. Returns `None` when the slot is missing.
pub fn read_os_keyring_secret(service: &str, account: &str) -> Option<String> {
    if !valid_segment(service) || !valid_segment(account) {
        return None;
    }
    #[cfg(target_os = "macos")]
    {
        read_command_secret(
            "security",
            &["find-generic-password", "-s", service, "-a", account, "-w"],
        )
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(secret) = read_command_secret(
            "secret-tool",
            &["lookup", "service", service, "account", account],
        ) {
            return Some(secret);
        }
        return read_command_secret(
            "secret-tool",
            &["lookup", "service", service, "username", account],
        );
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = (service, account);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::parse_os_keyring_ref;

    #[test]
    fn parse_os_keyring_ref_accepts_canonical_forms_and_rejects_unsafe() {
        assert_eq!(
            parse_os_keyring_ref("keychain://openai/default"),
            Some(("openai".to_owned(), "default".to_owned()))
        );
        assert_eq!(
            parse_os_keyring_ref("keychain:openai/work"),
            Some(("openai".to_owned(), "work".to_owned()))
        );
        assert!(parse_os_keyring_ref("keychain://openai/../etc").is_none());
        assert!(parse_os_keyring_ref("env:PROVIDER").is_none());
        assert!(parse_os_keyring_ref("sk-raw-secret").is_none());
    }
}
