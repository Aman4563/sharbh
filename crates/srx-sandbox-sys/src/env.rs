//! Environment scrubbing so child processes receive zero ambient secrets.

use std::collections::BTreeMap;

const BLOCKED_EXACT: &[&str] = &[
    "SSH_AUTH_SOCK",
    "AWS_ACCESS_KEY_ID",
    "AWS_SECRET_ACCESS_KEY",
    "AWS_SESSION_TOKEN",
    "OPENAI_API_KEY",
    "ANTHROPIC_API_KEY",
    "GH_TOKEN",
    "GITHUB_TOKEN",
    "GOOGLE_API_KEY",
    "GEMINI_API_KEY",
    "OPENROUTER_API_KEY",
    "HUGGING_FACE_HUB_TOKEN",
    "HF_TOKEN",
    "NPM_TOKEN",
    "CARGO_REGISTRY_TOKEN",
    "PYPI_API_TOKEN",
    "DOCKER_AUTH_CONFIG",
    "KUBECONFIG",
    "LD_PRELOAD",
    "LD_LIBRARY_PATH",
    "LD_AUDIT",
    "DYLD_INSERT_LIBRARIES",
    "DYLD_LIBRARY_PATH",
    "DYLD_FRAMEWORK_PATH",
    "BASH_ENV",
    "ENV",
    "PROMPT_COMMAND",
    "GIT_SSH_COMMAND",
    "GIT_ASKPASS",
    "SSH_ASKPASS",
    "NODE_OPTIONS",
    "PYTHONSTARTUP",
    "RUBYOPT",
    "PERL5OPT",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "CARGO_BUILD_RUSTC_WRAPPER",
    "DATABASE_URL",
    "GOOGLE_APPLICATION_CREDENTIALS",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "GIT_EXEC_PATH",
    "GIT_TEMPLATE_DIR",
    "GIT_PROXY_COMMAND",
    "GIT_EXTERNAL_DIFF",
    "GIT_PAGER",
    "PYTHONPATH",
    "PYTHONHOME",
    "PERL5LIB",
    "PERLLIB",
    "RUBYLIB",
    "NODE_PATH",
    "CLASSPATH",
    "ZDOTDIR",
    "IFS",
    "BASHOPTS",
    "SHELLOPTS",
    "PS4",
    "CDPATH",
    "FPATH",
    "PERL5DB",
    "PERL5DB_CMD",
    "PYTHONINSPECT",
    "PYTHONUSERBASE",
    "JAVA_TOOL_OPTIONS",
    "_JAVA_OPTIONS",
    "JDK_JAVA_OPTIONS",
    "GCONV_PATH",
    "GETCONF_DIR",
    "HOSTALIASES",
    "GLIBC_TUNABLES",
    "MALLOC_INSERT_LIBRARIES",
    "GIT_SSH",
    "GIT_CREDENTIAL_HELPER",
    "GIT_HTTP_EXTRAHEADER",
    "GIT_SSL_NO_VERIFY",
    "NETRC",
    "PGPASSFILE",
    "MYSQL_PWD",
    "COR_ENABLE_PROFILING",
    "COR_PROFILER",
    "COR_PROFILER_PATH",
    "CORECLR_ENABLE_PROFILING",
    "CORECLR_PROFILER",
    "CORECLR_PROFILER_PATH",
    "DOTNET_STARTUP_HOOKS",
    "DOTNET_ADDITIONAL_DEPS",
    "PATHEXT",
    "COMSPEC",
];

const BLOCKED_SUFFIXES: &[&str] = &[
    "_API_KEY",
    "_APIKEY",
    "_TOKEN",
    "_TOKENS",
    "_SECRET",
    "_SECRETS",
    "_SECRET_KEY",
    "_ACCESS_KEY",
    "_SIGNING_KEY",
    "_ENCRYPTION_KEY",
    "_PASSWORD",
    "_PASSWORDS",
    "_PASSWD",
    "_CREDENTIAL",
    "_CREDENTIALS",
    "_PRIVATE_KEY",
    "_PRIVATEKEY",
    "_COOKIE",
    "_DSN",
    "_AUTH",
    "_BEARER",
];

const BLOCKED_PREFIXES: &[&str] = &[
    "AZURE_",
    "AWS_",
    "SSH_",
    "GCP_",
    "CLOUDSDK_",
    "LD_",
    "DYLD_",
    "BASH_FUNC_",
    "GIT_CONFIG_",
    "SRX_RECONNECT_",
    "SRX_MASTER_KEY",
    "SRX_TOKEN_",
];

/// Base 3-OS allowlist for task environment subprocesses (`ADR-0044`).
/// Ambient `SRX_PORT*` is intentionally excluded; leased ports are injected via `pinned`.
const TASK_ENV_BASE_ALLOWLIST: &[&str] = &[
    "PATH",
    "LANG",
    "TERM",
    "TZ",
    "NO_COLOR",
    "HOME",
    "TMPDIR",
    "SYSTEMROOT",
    "WINDIR",
    "TEMP",
    "SRX_HOST",
];

/// Extra proxy/linker/runtime injection keys rejected by [`scrub_child_env_allowlist`].
const TASK_ENV_EXTRA_BLOCKED_EXACT: &[&str] = &[
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "SSL_CERT_FILE",
    "OPENSSL_CONF",
    "OPENSSL_ENGINES",
    "SSLKEYLOGFILE",
    "CURL_HOME",
    "LOCALDOMAIN",
    "RES_OPTIONS",
    "JVM_OPTS",
    "ELECTRON_RUN_AS_NODE",
];

/// Maximum entries permitted in `extra_allowlist` (`ADR-0044`).
pub const MAX_EXTRA_ENV_ALLOWLIST: usize = 16;
/// Maximum byte length for one `extra_allowlist` key (`ADR-0044`).
pub const MAX_EXTRA_ENV_KEY_BYTES: usize = 64;

fn is_valid_extra_allowlist_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= MAX_EXTRA_ENV_KEY_BYTES
        && key
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        && !matches!(key, "PATH" | "SRX_HOST")
        && !key.starts_with("SRX_PORT")
}

fn is_task_env_blocked(key: &str) -> bool {
    if is_blocked_env_key(key) {
        return true;
    }
    let upper = key.to_ascii_uppercase();
    if TASK_ENV_EXTRA_BLOCKED_EXACT.contains(&upper.as_str()) {
        return true;
    }
    if upper.starts_with("CARGO_TARGET_") && upper.ends_with("_RUNNER") {
        return true;
    }
    false
}

fn is_in_base_task_allowlist(key: &str) -> bool {
    let upper = key.to_ascii_uppercase();
    upper.starts_with("LC_") || TASK_ENV_BASE_ALLOWLIST.contains(&upper.as_str())
}

/// Filters `inherited` through the strict 3-OS base allowlist plus validated `extra_allowlist`,
/// rejecting secret/proxy/linker keys and ambient `SRX_PORT*`, then applies `pinned` last so
/// task manifests cannot override loopback bindings (`ADR-0044`).
pub fn scrub_child_env_allowlist(
    inherited: &[(String, String)],
    extra_allowlist: &[&str],
    pinned: &[(&str, &str)],
) -> Vec<(String, String)> {
    let mut allowed_extra: Vec<String> = Vec::new();
    for key in extra_allowlist.iter().take(MAX_EXTRA_ENV_ALLOWLIST) {
        if is_valid_extra_allowlist_key(key) && !is_task_env_blocked(key) {
            allowed_extra.push(key.to_ascii_uppercase());
        }
    }

    let mut out: BTreeMap<String, (String, String)> = BTreeMap::new();
    for (k, v) in inherited {
        if v.contains('\0') || is_task_env_blocked(k) {
            continue;
        }
        let upper = k.to_ascii_uppercase();
        if upper.starts_with("SRX_PORT") {
            continue;
        }
        if is_in_base_task_allowlist(k) || allowed_extra.contains(&upper) {
            out.insert(upper, (k.clone(), v.clone()));
        }
    }

    for (k, v) in pinned {
        if v.contains('\0') || is_blocked_env_key(k) {
            continue;
        }
        let upper = k.to_ascii_uppercase();
        out.insert(upper, ((*k).to_owned(), (*v).to_owned()));
    }

    out.into_values().collect()
}

/// Returns `true` when `key` matches a blocked secret, loader, or invalid variable name.
pub fn is_blocked_env_key(key: &str) -> bool {
    if key.is_empty()
        || key.len() > 256
        || key.contains('=')
        || key
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || crate::is_bidi_or_invisible(c))
    {
        return true;
    }
    let upper = key.to_ascii_uppercase();
    if BLOCKED_EXACT.contains(&upper.as_str()) {
        return true;
    }
    if BLOCKED_PREFIXES.iter().any(|p| upper.starts_with(p)) {
        return true;
    }
    if BLOCKED_SUFFIXES.iter().any(|s| upper.ends_with(s)) {
        return true;
    }
    false
}

/// Filters an explicit child environment map and drops all secret keys and NUL values.
///
/// Never reads ambient environment variables from the host process.
pub fn scrub_child_env(explicit: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    explicit
        .iter()
        .filter(|(k, v)| !is_blocked_env_key(k) && !v.contains('\0'))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// Provider keys harvested once at process start (`ADR-0034` `CUJ 1`).
pub const PROVIDER_API_KEY_ENV: &[&str] = &[
    "OPENAI_API_KEY",
    "ANTHROPIC_API_KEY",
    "GEMINI_API_KEY",
    "GOOGLE_API_KEY",
    "OPENROUTER_API_KEY",
    "HF_TOKEN",
    "HUGGING_FACE_HUB_TOKEN",
];

/// Removes one process environment key after a single harvest.
///
/// Call this before worker threads start. Rust `2024` marks [`std::env::remove_var`]
/// as unsafe because concurrent environment reads race.
pub fn unset_process_env(key: &str) {
    if key.is_empty() || key.contains('=') || key.contains('\0') {
        return;
    }
    // SAFETY: callers invoke this at process start, before worker threads spawn.
    #[allow(unsafe_code)]
    unsafe {
        std::env::remove_var(key);
    }
}

/// Unsets every harvested provider key and blocked secret suffix from this process.
pub fn unset_provider_secrets() {
    for key in PROVIDER_API_KEY_ENV {
        unset_process_env(key);
    }
}
