//! `srx models pull` locates a local engine or GGUF and records a loopback endpoint.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PROBE_PORTS: &[u16] = &[11434, 8080, 1234, 8000];
const ENDPOINT_FILE: &str = "llm-endpoint.toml";

fn default_state_dir(opt: Option<PathBuf>) -> PathBuf {
    if let Some(dir) = opt {
        return dir;
    }
    crate::default_state_dir()
}

fn weights_dir() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(xdg).join("srx/weights");
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(home).join("Library/Application Support/srx/weights");
    }
    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(home).join(".local/share/srx/weights");
    }
    std::env::temp_dir().join("srx-weights")
}

fn port_open(port: u16) -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&addr, Duration::from_millis(80)).is_ok()
}

fn first_open_loopback_port() -> Option<u16> {
    PROBE_PORTS.iter().copied().find(|port| port_open(*port))
}

fn write_endpoint(state_dir: &Path, port: u16) -> Result<PathBuf, String> {
    fs::create_dir_all(state_dir).map_err(|e| format!("create state dir: {e}"))?;
    let path = state_dir.join(ENDPOINT_FILE);
    let body = format!("host = \"127.0.0.1\"\nport = {port}\nprotocol = \"openai\"\n");
    let mut opts = OpenOptions::new();
    opts.create(true).write(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.mode(0o600);
    }
    let mut file = opts
        .open(&path)
        .map_err(|e| format!("write llm-endpoint.toml: {e}"))?;
    file.write_all(body.as_bytes())
        .map_err(|e| format!("write llm-endpoint.toml: {e}"))?;
    Ok(path)
}

fn find_gguf(from: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = from {
        let meta = fs::symlink_metadata(path).ok()?;
        if meta.file_type().is_file() && !meta.file_type().is_symlink() {
            return Some(path.to_path_buf());
        }
        return None;
    }
    let root = weights_dir();
    let entries = fs::read_dir(&root).ok()?;
    for entry in entries.flatten() {
        let candidate = entry.path().join("model.gguf");
        if let Ok(meta) = fs::symlink_metadata(&candidate)
            && meta.file_type().is_file()
            && !meta.file_type().is_symlink()
        {
            return Some(candidate);
        }
    }
    None
}

fn llama_server_bin() -> Option<PathBuf> {
    if let Some(bin) = srx_sys::resolve_helper_bin("llama-server") {
        return Some(bin);
    }
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join("llama-server");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn free_loopback_port() -> Result<u16, String> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("bind loopback port: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("read loopback port: {e}"))?
        .port();
    drop(listener);
    if port == 0 {
        return Err("loopback port is zero".to_owned());
    }
    Ok(port)
}

fn spawn_llama_server(bin: &Path, gguf: &Path, port: u16) -> Result<(), String> {
    Command::new(bin)
        .args([
            "--host",
            "127.0.0.1",
            "--port",
            &port.to_string(),
            "-m",
            &gguf.to_string_lossy(),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("spawn llama-server: {e}"))?;
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        if port_open(port) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err("llama-server did not open the loopback port".to_owned())
}

/// Pulls or discovers a local model and writes `llm-endpoint.toml`.
pub fn run_models_pull(
    from: Option<PathBuf>,
    state_dir: Option<PathBuf>,
    json: bool,
) -> Result<(), String> {
    if crate::init::is_airgap_env() && from.is_none() && first_open_loopback_port().is_none() {
        return Err(
            "SRX_AIRGAP=1 forbids a network model download. Pass --from <model.gguf> or start a loopback engine."
                .to_owned(),
        );
    }
    let state = default_state_dir(state_dir);
    if let Some(port) = first_open_loopback_port() {
        let path = write_endpoint(&state, port)?;
        if json {
            println!(
                "{{\"status\":\"ready\",\"host\":\"127.0.0.1\",\"port\":{port},\"source\":\"loopback\"}}"
            );
        } else {
            println!("Offline Local endpoint ready on 127.0.0.1:{port}");
            println!("Wrote {}", path.display());
        }
        return Ok(());
    }
    let Some(gguf) = find_gguf(from.as_deref()) else {
        return Err(
            "No local GGUF and no loopback engine. Place a model under the weights directory or pass --from <model.gguf>."
                .to_owned(),
        );
    };
    let Some(bin) = llama_server_bin() else {
        return Err(
            "llama-server is missing. Install a local engine, then rerun `srx models pull`."
                .to_owned(),
        );
    };
    let port = free_loopback_port()?;
    spawn_llama_server(&bin, &gguf, port)?;
    let path = write_endpoint(&state, port)?;
    if json {
        println!(
            "{{\"status\":\"ready\",\"host\":\"127.0.0.1\",\"port\":{port},\"source\":\"gguf\"}}"
        );
    } else {
        println!("Offline Local endpoint ready on 127.0.0.1:{port}");
        println!("Wrote {}", path.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::write_endpoint;
    use std::fs;

    #[test]
    fn write_endpoint_records_loopback_port() {
        let dir = std::env::temp_dir().join(format!("srx-models-pull-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = write_endpoint(&dir, 18080);
        assert!(path.is_ok());
        if let Ok(path) = path {
            let body = fs::read_to_string(&path);
            assert!(body.is_ok());
            if let Ok(body) = body {
                assert!(body.contains("port = 18080"));
                assert!(body.contains("127.0.0.1"));
            }
        }
        let _ = fs::remove_dir_all(&dir);
    }
}
