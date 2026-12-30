//! `srx-mcp listen`: serve external MCP clients over stdio or loopback `StreamableHTTP`.

use crate::{read_bounded_line, validate_app_control_cli_path};
use srx_mcp::{
    DaemonAppControlBackend, InboundMcpServer, LoopbackHttpServer, MAX_JSONRPC_FRAME_BYTES,
    MCP_HTTP_PATH, ServedToolGateConfig, generate_bearer_token,
};
use srx_proto::{EgressTier, SessionId};
use std::fs::OpenOptions;
use std::io::{self, Read, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

/// Hex characters of a generated token plus one line end.
const MAX_TOKEN_FILE_BYTES: u64 = 65;

struct ListenOpts {
    state_dir: PathBuf,
    repo_root: String,
    egress: EgressTier,
    allow_tools: Vec<String>,
    allow_mutations: bool,
    http: Option<(SocketAddr, PathBuf)>,
}

fn parse_listen_flags(flags: &[String]) -> Result<ListenOpts, String> {
    let mut state_dir = None;
    let mut repo_root = None;
    let mut egress = None;
    let mut http = None;
    let mut token_file = None;
    let mut allow_tools = Vec::new();
    let mut allow_mutations = false;
    let mut flags = flags.iter();
    while let Some(flag) = flags.next() {
        if flag == "--allow-mutations" {
            allow_mutations = true;
            continue;
        }
        let value = flags
            .next()
            .ok_or_else(|| format!("missing value for {flag}"))?;
        let slot = match flag.as_str() {
            "--state-dir" => &mut state_dir,
            "--repo-root" => &mut repo_root,
            "--egress" => &mut egress,
            "--http" => &mut http,
            "--token-file" => &mut token_file,
            "--allow-tool" => {
                allow_tools.push(value.clone());
                continue;
            }
            other => return Err(format!("unknown listen option: {other}")),
        };
        if slot.replace(value.clone()).is_some() {
            return Err(format!("duplicate flag {flag}"));
        }
    }
    let state_dir = state_dir.ok_or_else(|| "listen needs --state-dir <path>".to_owned())?;
    validate_app_control_cli_path(&state_dir, "--state-dir")?;
    let repo_root = repo_root.unwrap_or_else(|| ".".to_owned());
    validate_app_control_cli_path(&repo_root, "--repo-root")?;
    let egress = match egress.as_deref() {
        None | Some("airgap") => EgressTier::AirgapLocal,
        Some("lan") => EgressTier::LanVpnMesh,
        Some("internet") => EgressTier::InternetRelay,
        Some(_) => return Err("invalid --egress; expected airgap, lan, or internet".to_owned()),
    };
    let http = match (http, token_file) {
        (None, None) => None,
        (Some(addr), Some(token_file)) => {
            let addr: SocketAddr = addr
                .parse()
                .map_err(|_| "--http needs an IP address and port".to_owned())?;
            if !addr.ip().is_loopback() {
                return Err("--http accepts a loopback address only".to_owned());
            }
            validate_app_control_cli_path(&token_file, "--token-file")?;
            Some((addr, PathBuf::from(token_file)))
        }
        _ => return Err("--http and --token-file must be set together".to_owned()),
    };
    Ok(ListenOpts {
        state_dir: PathBuf::from(state_dir),
        repo_root,
        egress,
        allow_tools,
        allow_mutations,
        http,
    })
}

/// Reuses the token in a private token file, or creates the file with mode `0600`.
fn load_or_create_token(path: &Path) -> Result<String, String> {
    let fail = |what: &str| format!("token file '{}': {what}", path.display());
    let mut read_opts = OpenOptions::new();
    read_opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        read_opts.custom_flags(srx_sys::UNIX_O_NOFOLLOW | srx_sys::UNIX_O_NONBLOCK);
    }
    match read_opts.open(path) {
        Ok(file) => {
            let meta = file.metadata().map_err(|e| fail(&e.to_string()))?;
            if !meta.file_type().is_file() {
                return Err(fail("it is not a regular file"));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if meta.mode() & 0o077 != 0 {
                    return Err(fail("group or other users can access it"));
                }
                // Another user can plant a private file that holds a token they know.
                let euid = srx_sandbox_sys::current_euid().map_err(|e| fail(&e.to_string()))?;
                if meta.uid() != euid {
                    return Err(fail("another user owns it"));
                }
                if meta.nlink() != 1 {
                    return Err(fail("hardlinked token files are refused"));
                }
            }
            if meta.len() > MAX_TOKEN_FILE_BYTES {
                return Err(fail("it exceeds the maximum token file size"));
            }
            let mut bytes = Vec::with_capacity(usize::try_from(MAX_TOKEN_FILE_BYTES).unwrap_or(65));
            file.take(MAX_TOKEN_FILE_BYTES + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| fail(&e.to_string()))?;
            if bytes.len() as u64 > MAX_TOKEN_FILE_BYTES {
                bytes.fill(0);
                std::hint::black_box(&bytes);
                return Err(fail("it exceeds the maximum token file size"));
            }
            let token = bytes.trim_ascii_end();
            let valid = token.len() == 64 && token.iter().all(u8::is_ascii_hexdigit);
            let out = if valid {
                Some(String::from_utf8_lossy(token).into_owned())
            } else {
                None
            };
            bytes.fill(0);
            std::hint::black_box(&bytes);
            out.ok_or_else(|| fail("it does not hold a listener token"))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let token = generate_bearer_token().map_err(|e| e.to_string())?;
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600).custom_flags(srx_sys::UNIX_O_NOFOLLOW);
            }
            options
                .open(path)
                .and_then(|mut file| writeln!(file, "{token}"))
                .map_err(|e| fail(&e.to_string()))?;
            Ok(token)
        }
        Err(e) => Err(fail(&e.to_string())),
    }
}

pub(crate) fn run_listen(flags: &[String]) -> Result<(), String> {
    let opts = parse_listen_flags(flags)?;
    let backend =
        DaemonAppControlBackend::new(opts.state_dir, opts.repo_root).map_err(|e| e.to_string())?;
    let server = InboundMcpServer::new(
        backend,
        ServedToolGateConfig {
            session_id: SessionId([1u8; 16]),
            egress_tier: opts.egress,
            allowed_tools: opts.allow_tools,
            allow_mutations: opts.allow_mutations,
        },
    )
    .map_err(|e| e.to_string())?;

    if let Some((addr, token_file)) = opts.http {
        let token = load_or_create_token(&token_file)?;
        let listener = LoopbackHttpServer::bind(addr, &token).map_err(|e| e.to_string())?;
        // A closed stderr must not stop the listener, so ignore a write failure.
        let _ = writeln!(
            io::stderr(),
            "srx-mcp listen: http://{}{MCP_HTTP_PATH} token_file={}",
            listener.local_addr(),
            token_file.display()
        );
        return listener
            .serve(|frame: &[u8]| server.handle_message(frame))
            .map_err(|e| e.to_string());
    }

    let mut stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    while let Some(line) = read_bounded_line(&mut stdin, MAX_JSONRPC_FRAME_BYTES)? {
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        if let Some(mut reply) = server.handle_message(&line) {
            reply.push(b'\n');
            stdout
                .write_all(&reply)
                .and_then(|()| stdout.flush())
                .map_err(|e| format!("failed writing NDJSON stdout: {e}"))?;
        }
    }
    Ok(())
}
