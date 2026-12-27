#![forbid(unsafe_code)]

//! Live `RFC 10024` `X25519MLKEM768` TLS 1.3 end-to-end tests routed through `BlindTlsRelayServer`.

use rcgen::{
    BasicConstraints, CertificateParams, DnType, IsCa, Issuer, KeyPair, PKCS_ECDSA_P256_SHA256,
};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use rustls::{
    ClientConnection, NamedGroup, ProtocolVersion, RootCertStore, ServerConfig, ServerConnection,
};
use srx_relay::{BlindTlsRelayServer, RelayConfig};
use std::io::{self, Read, Write};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const TEST_HOST: &str = "pqc-relay.srx.local";
const APP_DATA_LEN: usize = 4_096;
const IO_TIMEOUT: Duration = Duration::from_secs(10);

struct AbortOnDrop<T>(tokio::task::JoinHandle<T>);

impl<T> Drop for AbortOnDrop<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

fn make_cert_material(
    host: &str,
) -> Result<
    (
        CertificateDer<'static>,
        PrivateKeyDer<'static>,
        RootCertStore,
    ),
    String,
> {
    let mut ca_params =
        CertificateParams::new(Vec::<String>::new()).map_err(|e| format!("ca params: {e}"))?;
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params
        .distinguished_name
        .push(DnType::CommonName, "srx-relay-pqc-e2e-ca");
    let ca_key =
        KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).map_err(|e| format!("ca key: {e}"))?;
    let ca_cert = ca_params
        .self_signed(&ca_key)
        .map_err(|e| format!("ca self_signed: {e}"))?;
    let ca_issuer = Issuer::new(ca_params, ca_key);

    let srv_params =
        CertificateParams::new(vec![host.to_owned()]).map_err(|e| format!("srv params: {e}"))?;
    let srv_key =
        KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).map_err(|e| format!("srv key: {e}"))?;
    let srv_cert = srv_params
        .signed_by(&srv_key, &ca_issuer)
        .map_err(|e| format!("srv sign: {e}"))?;
    let srv_der = PrivateKeyDer::try_from(srv_key.serialize_der())
        .map_err(|e| format!("srv key der: {e}"))?;

    let mut roots = RootCertStore::empty();
    roots
        .add(ca_cert.der().clone())
        .map_err(|e| format!("add root: {e}"))?;
    Ok((srv_cert.der().clone(), srv_der, roots))
}

fn reframe_tls_handshake_records(
    wire: &[u8],
    max_record_payload: usize,
) -> Result<(Vec<u8>, usize), String> {
    if max_record_payload == 0 {
        return Err("max_record_payload must be non-zero".to_owned());
    }
    let mut out = Vec::with_capacity(wire.len().saturating_add(32));
    let mut pos = 0usize;
    let mut hs_records = 0usize;
    while pos < wire.len() {
        let header_end = pos
            .checked_add(5)
            .ok_or_else(|| "TLS header offset overflow".to_owned())?;
        if header_end > wire.len() {
            return Err("truncated TLS record header".to_owned());
        }
        let content_type = wire[pos];
        let maj = wire[pos + 1];
        let min = wire[pos + 2];
        let rec_len = usize::from(u16::from_be_bytes([wire[pos + 3], wire[pos + 4]]));
        let rec_end = header_end
            .checked_add(rec_len)
            .ok_or_else(|| "TLS record length overflow".to_owned())?;
        if rec_end > wire.len() {
            return Err("truncated TLS record payload".to_owned());
        }
        let payload = &wire[header_end..rec_end];
        if content_type == 0x16 {
            for chunk in payload.chunks(max_record_payload) {
                let chunk_len = u16::try_from(chunk.len())
                    .map_err(|_| "chunk length exceeds u16".to_owned())?
                    .to_be_bytes();
                out.extend_from_slice(&[content_type, maj, min, chunk_len[0], chunk_len[1]]);
                out.extend_from_slice(chunk);
                hs_records = hs_records.saturating_add(1);
            }
        } else {
            out.extend_from_slice(&wire[pos..rec_end]);
        }
        pos = rec_end;
    }
    Ok((out, hs_records))
}

async fn flush_client_tls(
    stream: &mut TcpStream,
    client: &mut ClientConnection,
) -> Result<(), String> {
    let mut out = Vec::new();
    while client.wants_write() {
        out.clear();
        client
            .write_tls(&mut out)
            .map_err(|e| format!("client write_tls: {e}"))?;
        if !out.is_empty() {
            stream
                .write_all(&out)
                .await
                .map_err(|e| format!("client tcp write: {e}"))?;
        }
    }
    stream
        .flush()
        .await
        .map_err(|e| format!("client tcp flush: {e}"))?;
    Ok(())
}

async fn flush_server_tls(
    stream: &mut TcpStream,
    server: &mut ServerConnection,
) -> Result<(), String> {
    let mut out = Vec::new();
    while server.wants_write() {
        out.clear();
        server
            .write_tls(&mut out)
            .map_err(|e| format!("server write_tls: {e}"))?;
        if !out.is_empty() {
            stream
                .write_all(&out)
                .await
                .map_err(|e| format!("server tcp write: {e}"))?;
        }
    }
    stream
        .flush()
        .await
        .map_err(|e| format!("server tcp flush: {e}"))?;
    Ok(())
}

async fn drive_client_tls(
    stream: &mut TcpStream,
    client: &mut ClientConnection,
    reframe_max_record: Option<usize>,
    first_flight_chunk: Option<usize>,
) -> Result<(usize, usize), String> {
    let mut first_flight = Vec::new();
    while client.wants_write() {
        client
            .write_tls(&mut first_flight)
            .map_err(|e| format!("client first flight write_tls: {e}"))?;
    }
    if first_flight.is_empty() {
        return Err("client produced empty initial ClientHello flight".to_owned());
    }
    let first_flight_bytes = first_flight.len();
    let (wire, hs_records) = match reframe_max_record {
        Some(max_rec) => reframe_tls_handshake_records(&first_flight, max_rec)?,
        None => (first_flight, 1usize),
    };
    match first_flight_chunk {
        Some(chunk_size) if chunk_size > 0 => {
            for chunk in wire.chunks(chunk_size) {
                stream
                    .write_all(chunk)
                    .await
                    .map_err(|e| format!("client segmented write: {e}"))?;
                stream
                    .flush()
                    .await
                    .map_err(|e| format!("client segmented flush: {e}"))?;
            }
        }
        _ => {
            stream
                .write_all(&wire)
                .await
                .map_err(|e| format!("client initial write: {e}"))?;
            stream
                .flush()
                .await
                .map_err(|e| format!("client initial flush: {e}"))?;
        }
    }

    let mut read_buf = [0u8; 4_096];
    for _ in 0..64 {
        if !client.is_handshaking() {
            flush_client_tls(stream, client).await?;
            return Ok((first_flight_bytes, hs_records));
        }
        let n = stream
            .read(&mut read_buf)
            .await
            .map_err(|e| format!("client tcp read: {e}"))?;
        if n == 0 {
            return Err("peer closed connection during TLS handshake".to_owned());
        }
        let mut slice = &read_buf[..n];
        while !slice.is_empty() {
            client
                .read_tls(&mut slice)
                .map_err(|e| format!("client read_tls: {e}"))?;
            client
                .process_new_packets()
                .map_err(|e| format!("client process_new_packets: {e}"))?;
        }
        flush_client_tls(stream, client).await?;
    }
    Err("client TLS handshake did not finish within 64 reads".to_owned())
}

async fn drive_server_tls(
    stream: &mut TcpStream,
    server: &mut ServerConnection,
) -> Result<(), String> {
    let mut read_buf = [0u8; 4_096];
    for _ in 0..64 {
        if !server.is_handshaking() {
            flush_server_tls(stream, server).await?;
            return Ok(());
        }
        let n = stream
            .read(&mut read_buf)
            .await
            .map_err(|e| format!("server tcp read: {e}"))?;
        if n == 0 {
            return Err("client closed connection during TLS handshake".to_owned());
        }
        let mut slice = &read_buf[..n];
        while !slice.is_empty() {
            server
                .read_tls(&mut slice)
                .map_err(|e| format!("server read_tls: {e}"))?;
            server
                .process_new_packets()
                .map_err(|e| format!("server process_new_packets: {e}"))?;
        }
        flush_server_tls(stream, server).await?;
    }
    Err("server TLS handshake did not finish within 64 reads".to_owned())
}

async fn write_tls_app_data_client(
    stream: &mut TcpStream,
    client: &mut ClientConnection,
    payload: &[u8],
) -> Result<(), String> {
    client
        .writer()
        .write_all(payload)
        .map_err(|e| format!("client writer: {e}"))?;
    flush_client_tls(stream, client).await
}

async fn write_tls_app_data_server(
    stream: &mut TcpStream,
    server: &mut ServerConnection,
    payload: &[u8],
) -> Result<(), String> {
    server
        .writer()
        .write_all(payload)
        .map_err(|e| format!("server writer: {e}"))?;
    flush_server_tls(stream, server).await
}

async fn read_tls_app_data_client(
    stream: &mut TcpStream,
    client: &mut ClientConnection,
    expected_len: usize,
) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(expected_len);
    let mut wire = [0u8; 4_096];
    let mut plain = [0u8; 4_096];
    while out.len() < expected_len {
        let mut progressed = false;
        loop {
            match client.reader().read(&mut plain) {
                Ok(0) => break,
                Ok(n) => {
                    out.extend_from_slice(&plain[..n]);
                    progressed = true;
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(format!("client reader: {e}")),
            }
        }
        if out.len() >= expected_len {
            break;
        }
        let n = stream
            .read(&mut wire)
            .await
            .map_err(|e| format!("client app tcp read: {e}"))?;
        if n == 0 {
            if !progressed {
                return Err(format!(
                    "client hit EOF after {} of {expected_len} app bytes",
                    out.len()
                ));
            }
            break;
        }
        let mut slice = &wire[..n];
        while !slice.is_empty() {
            client
                .read_tls(&mut slice)
                .map_err(|e| format!("client app read_tls: {e}"))?;
            client
                .process_new_packets()
                .map_err(|e| format!("client app process_new_packets: {e}"))?;
        }
        flush_client_tls(stream, client).await?;
    }
    Ok(out)
}

async fn read_tls_app_data_server(
    stream: &mut TcpStream,
    server: &mut ServerConnection,
    expected_len: usize,
) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(expected_len);
    let mut wire = [0u8; 4_096];
    let mut plain = [0u8; 4_096];
    while out.len() < expected_len {
        let mut progressed = false;
        loop {
            match server.reader().read(&mut plain) {
                Ok(0) => break,
                Ok(n) => {
                    out.extend_from_slice(&plain[..n]);
                    progressed = true;
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(format!("server reader: {e}")),
            }
        }
        if out.len() >= expected_len {
            break;
        }
        let n = stream
            .read(&mut wire)
            .await
            .map_err(|e| format!("server app tcp read: {e}"))?;
        if n == 0 {
            if !progressed {
                return Err(format!(
                    "server hit EOF after {} of {expected_len} app bytes",
                    out.len()
                ));
            }
            break;
        }
        let mut slice = &wire[..n];
        while !slice.is_empty() {
            server
                .read_tls(&mut slice)
                .map_err(|e| format!("server app read_tls: {e}"))?;
            server
                .process_new_packets()
                .map_err(|e| format!("server app process_new_packets: {e}"))?;
        }
        flush_server_tls(stream, server).await?;
    }
    Ok(out)
}

fn client_payload() -> Vec<u8> {
    (0..APP_DATA_LEN).map(|i| (i % 251) as u8).collect()
}

fn server_payload() -> Vec<u8> {
    (0..APP_DATA_LEN)
        .map(|i| ((i.saturating_mul(7).saturating_add(13)) % 251) as u8)
        .collect()
}

async fn exchange_app_data_client(
    stream: &mut TcpStream,
    client: &mut ClientConnection,
) -> Result<(), String> {
    let tx = client_payload();
    let expected_rx = server_payload();
    write_tls_app_data_client(stream, client, &tx).await?;
    let rx = read_tls_app_data_client(stream, client, expected_rx.len()).await?;
    if rx != expected_rx {
        return Err("client decrypted app-data mismatch".to_owned());
    }
    Ok(())
}

async fn exchange_app_data_server(
    stream: &mut TcpStream,
    server: &mut ServerConnection,
) -> Result<(), String> {
    let expected_rx = client_payload();
    let tx = server_payload();
    let rx = read_tls_app_data_server(stream, server, expected_rx.len()).await?;
    if rx != expected_rx {
        return Err("server decrypted app-data mismatch".to_owned());
    }
    write_tls_app_data_server(stream, server, &tx).await
}

#[tokio::test]
async fn live_blind_tls_relay_routes_real_x25519mlkem768_tls13_handshake_and_app_data()
-> Result<(), String> {
    let (srv_cert, srv_key, roots) = make_cert_material(TEST_HOST)?;
    if !srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        assert!(srx_sandbox::X25519MLKEM768.start().is_err());
        assert!(srx_sandbox::build_pqc_tls13_client_config(roots).is_err());
        return Ok(());
    }

    let client_cfg = Arc::new(
        srx_sandbox::build_pqc_tls13_client_config(roots)
            .map_err(|e| format!("build_pqc_tls13_client_config: {e}"))?,
    );
    let server_cfg = Arc::new(
        ServerConfig::builder_with_provider(Arc::new(srx_sandbox::pqc_ring_provider()))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|e| format!("server versions: {e}"))?
            .with_no_client_auth()
            .with_single_cert(vec![srv_cert], srv_key)
            .map_err(|e| format!("server cert: {e}"))?,
    );

    let backend_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("bind backend: {e}"))?;
    let backend_addr = backend_listener
        .local_addr()
        .map_err(|e| format!("backend addr: {e}"))?;
    let backend_task = tokio::spawn(async move {
        for case_idx in 0..2usize {
            let (mut stream, _) = tokio::time::timeout(IO_TIMEOUT, backend_listener.accept())
                .await
                .map_err(|_| format!("backend accept timeout on case {case_idx}"))?
                .map_err(|e| format!("backend accept case {case_idx}: {e}"))?;
            let mut server = ServerConnection::new(Arc::clone(&server_cfg))
                .map_err(|e| format!("server conn case {case_idx}: {e}"))?;
            tokio::time::timeout(IO_TIMEOUT, drive_server_tls(&mut stream, &mut server))
                .await
                .map_err(|_| format!("server handshake timeout on case {case_idx}"))??;
            assert_eq!(server.protocol_version(), Some(ProtocolVersion::TLSv1_3));
            assert_eq!(
                server.negotiated_key_exchange_group().map(|g| g.name()),
                Some(NamedGroup::X25519MLKEM768)
            );
            tokio::time::timeout(
                IO_TIMEOUT,
                exchange_app_data_server(&mut stream, &mut server),
            )
            .await
            .map_err(|_| format!("server app data timeout on case {case_idx}"))??;
        }
        Ok::<(), String>(())
    });

    let cfg = RelayConfig {
        handshake_timeout_ms: 2_000,
        ..RelayConfig::default()
    };
    let relay = BlindTlsRelayServer::new(cfg).map_err(|e| format!("relay new: {e}"))?;
    relay
        .register_route(TEST_HOST, backend_addr)
        .await
        .map_err(|e| format!("register route: {e}"))?;
    let relay_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("bind relay: {e}"))?;
    let relay_addr = relay_listener
        .local_addr()
        .map_err(|e| format!("relay addr: {e}"))?;
    let relay_bg = relay.clone();
    let _relay_guard = AbortOnDrop(tokio::spawn(async move {
        let _ = relay_bg.serve(relay_listener).await;
    }));

    // Case 1: Single-record real rustls X25519MLKEM768 ClientHello (> 1,280 B).
    let sni = ServerName::try_from(TEST_HOST).map_err(|e| format!("server name: {e}"))?;
    let mut c1_stream = TcpStream::connect(relay_addr)
        .await
        .map_err(|e| format!("case1 connect: {e}"))?;
    let mut c1 = ClientConnection::new(Arc::clone(&client_cfg), sni.clone())
        .map_err(|e| format!("case1 client conn: {e}"))?;
    let (single_flight, _single_recs) = tokio::time::timeout(
        IO_TIMEOUT,
        drive_client_tls(&mut c1_stream, &mut c1, None, None),
    )
    .await
    .map_err(|_| "case1 handshake timeout".to_owned())??;
    assert!(
        single_flight > 1_280,
        "expected X25519MLKEM768 ClientHello > 1280 B, got {single_flight}"
    );
    assert_eq!(c1.protocol_version(), Some(ProtocolVersion::TLSv1_3));
    assert_eq!(
        c1.negotiated_key_exchange_group().map(|g| g.name()),
        Some(NamedGroup::X25519MLKEM768)
    );
    tokio::time::timeout(
        IO_TIMEOUT,
        exchange_app_data_client(&mut c1_stream, &mut c1),
    )
    .await
    .map_err(|_| "case1 app data timeout".to_owned())??;
    drop(c1_stream);

    // Case 2: Multi-record 512 B TLS 0x16 reframing delivered in 64 B TCP segments.
    let mut c2_stream = TcpStream::connect(relay_addr)
        .await
        .map_err(|e| format!("case2 connect: {e}"))?;
    let mut c2 = ClientConnection::new(Arc::clone(&client_cfg), sni)
        .map_err(|e| format!("case2 client conn: {e}"))?;
    let (multi_flight, hs_records) = tokio::time::timeout(
        IO_TIMEOUT,
        drive_client_tls(&mut c2_stream, &mut c2, Some(512), Some(64)),
    )
    .await
    .map_err(|_| "case2 handshake timeout".to_owned())??;
    assert!(
        multi_flight > 1_280,
        "expected reframed X25519MLKEM768 ClientHello > 1280 B, got {multi_flight}"
    );
    assert!(
        hs_records >= 3,
        "expected >= 3 TLS 0x16 records in reframed ClientHello, got {hs_records}"
    );
    assert_eq!(c2.protocol_version(), Some(ProtocolVersion::TLSv1_3));
    assert_eq!(
        c2.negotiated_key_exchange_group().map(|g| g.name()),
        Some(NamedGroup::X25519MLKEM768)
    );
    tokio::time::timeout(
        IO_TIMEOUT,
        exchange_app_data_client(&mut c2_stream, &mut c2),
    )
    .await
    .map_err(|_| "case2 app data timeout".to_owned())??;
    drop(c2_stream);

    // Case 3: Unregistered SNI fails closed at the relay without forwarding.
    let unknown_sni =
        ServerName::try_from("unknown.srx.local").map_err(|e| format!("unknown sni: {e}"))?;
    let mut c3_stream = TcpStream::connect(relay_addr)
        .await
        .map_err(|e| format!("case3 connect: {e}"))?;
    let mut c3 = ClientConnection::new(Arc::clone(&client_cfg), unknown_sni)
        .map_err(|e| format!("case3 client conn: {e}"))?;
    let unknown_res = tokio::time::timeout(
        IO_TIMEOUT,
        drive_client_tls(&mut c3_stream, &mut c3, None, None),
    )
    .await
    .map_err(|_| "case3 unregistered SNI handshake timeout".to_owned())?;
    assert!(
        unknown_res.is_err(),
        "expected BlindTlsRelayServer to reject unregistered SNI"
    );

    backend_task
        .await
        .map_err(|e| format!("backend task join: {e}"))??;
    println!(
        "pqc-relay-e2e: live X25519MLKEM768 handshake verified (single_flight={single_flight}B, multi_records={hs_records})"
    );
    Ok(())
}
