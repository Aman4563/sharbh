//! Relay configuration schema matching `cargo xtask package --target relay`.

use crate::RelayError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::Path;

/// Maximum bytes read from an unauthenticated TLS `ClientHello` (`CLB-05`).
pub const MAX_ALLOWED_CLIENT_HELLO_BYTES: usize = 4_096;
/// Maximum timeout in ms for an unauthenticated TLS handshake read (`CLB-05`).
pub const MAX_ALLOWED_HANDSHAKE_TIMEOUT_MS: u64 = 2_000;
/// Maximum concurrent streams permitted per tenant.
pub const MAX_STREAMS_PER_TENANT: u32 = 10_000;
/// Maximum tenant bandwidth limit in Mbps.
pub const MAX_BANDWIDTH_MBPS: u32 = 100_000;
/// Maximum offline blind-mailbox retention in days.
pub const MAX_MAILBOX_TTL_DAYS: u32 = 14;

/// Configuration file schema for `srx-relay.toml`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelayConfig {
    pub config_version: u32,
    pub listen_addr: String,
    pub max_client_hello_bytes: usize,
    pub handshake_timeout_ms: u64,
    pub max_streams_per_tenant: u32,
    pub max_bandwidth_mbps: u32,
    pub mailbox_ttl_days: u32,
    /// Static blind-TLS routes from SNI name to backend address. The relay resolves no DNS.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub routes: BTreeMap<String, SocketAddr>,
}

impl Default for RelayConfig {
    fn default() -> Self {
        Self {
            config_version: 1,
            listen_addr: "127.0.0.1:8443".to_owned(),
            max_client_hello_bytes: MAX_ALLOWED_CLIENT_HELLO_BYTES,
            handshake_timeout_ms: MAX_ALLOWED_HANDSHAKE_TIMEOUT_MS,
            max_streams_per_tenant: 32,
            max_bandwidth_mbps: 50,
            mailbox_ttl_days: 14,
            routes: BTreeMap::new(),
        }
    }
}

impl RelayConfig {
    /// Parses and validates a `srx-relay.toml` string.
    pub fn parse_toml(raw: &str) -> Result<Self, RelayError> {
        const MAX_CONFIG_BYTES: usize = 64 * 1024;
        if raw.len() > MAX_CONFIG_BYTES {
            return Err(RelayError::ConfigInvalid {
                detail: format!("relay config exceeds {MAX_CONFIG_BYTES}-byte limit"),
            });
        }
        if raw.chars().any(|c| {
            crate::is_invisible_format(c) || (c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
        }) {
            return Err(RelayError::ConfigInvalid {
                detail: "relay config contains control, bidirectional, or invisible characters"
                    .to_owned(),
            });
        }
        let cfg: Self = toml::from_str(raw).map_err(|e| RelayError::ConfigInvalid {
            detail: format!("invalid TOML: {e}"),
        })?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads and validates a `srx-relay.toml` file from disk (non-symlink, capped at `64 KiB`).
    pub fn load_file(path: &Path) -> Result<Self, RelayError> {
        use std::io::Read;
        use std::path::Component;
        const MAX_CONFIG_BYTES: u64 = 64 * 1024;
        if path.as_os_str().is_empty()
            || path
                .to_string_lossy()
                .chars()
                .any(|c| c.is_control() || crate::is_invisible_format(c))
            || path.components().any(|c| matches!(c, Component::ParentDir))
        {
            return Err(RelayError::ConfigInvalid {
                detail:
                    "relay config path is empty, traverses parent, or contains control/bidi chars"
                        .to_owned(),
            });
        }
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
            && let Ok(parent_meta) = std::fs::symlink_metadata(parent)
            && (parent_meta.file_type().is_symlink() || !parent_meta.file_type().is_dir())
        {
            return Err(RelayError::ConfigInvalid {
                detail: "relay config parent directory must not be a symlink".to_owned(),
            });
        }
        let pre_meta =
            std::fs::symlink_metadata(path).map_err(|e| RelayError::Io(e.to_string()))?;
        if pre_meta.file_type().is_symlink() || !pre_meta.file_type().is_file() {
            return Err(RelayError::ConfigInvalid {
                detail: "relay config must be a regular non-symlink file".to_owned(),
            });
        }
        let file =
            srx_sys::open_regular_read_nofollow(path).map_err(|e| RelayError::Io(e.to_string()))?;
        let meta = file.metadata().map_err(|e| RelayError::Io(e.to_string()))?;
        if !meta.file_type().is_file() {
            return Err(RelayError::ConfigInvalid {
                detail: "relay config must be a regular file".to_owned(),
            });
        }
        if meta.len() > MAX_CONFIG_BYTES {
            return Err(RelayError::ConfigInvalid {
                detail: format!("relay config exceeds {MAX_CONFIG_BYTES}-byte limit"),
            });
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if meta.dev() != pre_meta.dev() || meta.ino() != pre_meta.ino() {
                return Err(RelayError::ConfigInvalid {
                    detail: "relay config changed during open".to_owned(),
                });
            }
            if meta.nlink() != 1 {
                return Err(RelayError::ConfigInvalid {
                    detail: "relay config must not have multiple hardlinks".to_owned(),
                });
            }
        }
        let mut buf = Vec::new();
        file.take(MAX_CONFIG_BYTES + 1)
            .read_to_end(&mut buf)
            .map_err(|e| RelayError::Io(e.to_string()))?;
        if (buf.len() as u64) > MAX_CONFIG_BYTES {
            return Err(RelayError::ConfigInvalid {
                detail: format!("relay config exceeds {MAX_CONFIG_BYTES}-byte limit"),
            });
        }
        let raw = std::str::from_utf8(&buf).map_err(|_| RelayError::ConfigInvalid {
            detail: "relay config is not valid UTF-8".to_owned(),
        })?;
        Self::parse_toml(raw)
    }

    /// Enforces version and hard security caps on relay configuration.
    pub fn validate(&self) -> Result<(), RelayError> {
        if self.config_version != 1 {
            return Err(RelayError::ConfigInvalid {
                detail: format!("unsupported config_version {}", self.config_version),
            });
        }
        if self.listen_addr.trim().is_empty() || self.listen_addr.trim() != self.listen_addr {
            return Err(RelayError::ConfigInvalid {
                detail: "listen_addr must be a trimmed socket address".to_owned(),
            });
        }
        let Ok(addr) = self.listen_addr.parse::<std::net::SocketAddr>() else {
            return Err(RelayError::ConfigInvalid {
                detail: "listen_addr must be a valid socket address".to_owned(),
            });
        };
        if addr.port() == 0 || addr.ip().is_multicast() {
            return Err(RelayError::ConfigInvalid {
                detail: "listen_addr port must be non-zero and IP must not be multicast".to_owned(),
            });
        }
        if self.max_client_hello_bytes == 0
            || self.max_client_hello_bytes > MAX_ALLOWED_CLIENT_HELLO_BYTES
        {
            return Err(RelayError::ConfigInvalid {
                detail: format!(
                    "max_client_hello_bytes must be between 1 and {MAX_ALLOWED_CLIENT_HELLO_BYTES}"
                ),
            });
        }
        if self.handshake_timeout_ms == 0
            || self.handshake_timeout_ms > MAX_ALLOWED_HANDSHAKE_TIMEOUT_MS
        {
            return Err(RelayError::ConfigInvalid {
                detail: format!(
                    "handshake_timeout_ms must be between 1 and {MAX_ALLOWED_HANDSHAKE_TIMEOUT_MS}"
                ),
            });
        }
        if self.max_streams_per_tenant == 0 || self.max_streams_per_tenant > MAX_STREAMS_PER_TENANT
        {
            return Err(RelayError::ConfigInvalid {
                detail: format!(
                    "max_streams_per_tenant must be between 1 and {MAX_STREAMS_PER_TENANT}"
                ),
            });
        }
        if self.max_bandwidth_mbps == 0 || self.max_bandwidth_mbps > MAX_BANDWIDTH_MBPS {
            return Err(RelayError::ConfigInvalid {
                detail: format!("max_bandwidth_mbps must be between 1 and {MAX_BANDWIDTH_MBPS}"),
            });
        }
        if self.mailbox_ttl_days == 0 || self.mailbox_ttl_days > MAX_MAILBOX_TTL_DAYS {
            return Err(RelayError::ConfigInvalid {
                detail: format!("mailbox_ttl_days must be between 1 and {MAX_MAILBOX_TTL_DAYS}"),
            });
        }
        if self.routes.len() > crate::MAX_SNI_ROUTES {
            return Err(RelayError::ConfigInvalid {
                detail: format!("routes exceed {} entries", crate::MAX_SNI_ROUTES),
            });
        }
        for (sni, target) in &self.routes {
            crate::validate_sni_hostname(sni)?;
            // The accept path looks up the lowercase ClientHello name.
            if sni.bytes().any(|b| b.is_ascii_uppercase()) {
                return Err(RelayError::ConfigInvalid {
                    detail: "route SNI names must be lowercase".to_owned(),
                });
            }
            if target.port() == 0 || crate::sni::is_forbidden_route_ip(target.ip()) {
                return Err(RelayError::ConfigInvalid {
                    detail: "SNI route target address or port is forbidden".to_owned(),
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_port_zero_multicast_listen_addr_and_control_chars_in_toml() {
        for bad in [
            "127.0.0.1:0",
            "[::1]:0",
            "224.0.0.1:8443",
            " 127.0.0.1:8443",
        ] {
            let cfg = RelayConfig {
                listen_addr: bad.to_owned(),
                ..RelayConfig::default()
            };
            assert!(cfg.validate().is_err(), "expected rejection for {bad}");
        }

        let toml_with_esc = "config_version = 1\n# \x1b[31m\nlisten_addr = \"127.0.0.1:8443\"\n";
        assert!(RelayConfig::parse_toml(toml_with_esc).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn load_file_rejects_symlink_parent_directory() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "srx-relay-cfg-parent-{}-{nanos}",
            std::process::id()
        ));
        let real_sub = dir.join("real");
        let _ = std::fs::create_dir_all(&real_sub);
        let real_cfg = real_sub.join("relay.toml");
        let body = "config_version = 1\nlisten_addr = \"127.0.0.1:8443\"\nmax_client_hello_bytes = 4096\nhandshake_timeout_ms = 2000\nmax_streams_per_tenant = 32\nmax_bandwidth_mbps = 50\nmailbox_ttl_days = 14\n";
        let _ = std::fs::write(&real_cfg, body);
        let link_sub = dir.join("link");
        let _ = std::os::unix::fs::symlink(&real_sub, &link_sub);
        assert!(RelayConfig::load_file(&link_sub.join("relay.toml")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn load_file_rejects_hardlinked_config_file() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "srx-relay-cfg-hardlink-{}-{nanos}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let cfg_path = dir.join("relay.toml");
        let body = "config_version = 1\nlisten_addr = \"127.0.0.1:8443\"\nmax_client_hello_bytes = 4096\nhandshake_timeout_ms = 2000\nmax_streams_per_tenant = 32\nmax_bandwidth_mbps = 50\nmailbox_ttl_days = 14\n";
        let _ = std::fs::write(&cfg_path, body);
        assert!(RelayConfig::load_file(&cfg_path).is_ok());
        let extra_link = dir.join("relay-alias.toml");
        let _ = std::fs::hard_link(&cfg_path, &extra_link);
        assert!(RelayConfig::load_file(&cfg_path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
