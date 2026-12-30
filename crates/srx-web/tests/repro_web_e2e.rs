#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Zero-JS `srx-web` `RFC-C1` incident reproducer routes, CSP, XSS/BiDi escaping, and CSRF tests.

use srx_proto::{
    DivergencePoint, EgressTier, FidelityBadge, ReproInspectResp, ReproOutcome, ScrubMode,
};
use srx_web::repro::{
    ReproDetailPageModel, ReproListPageModel, render_repro_detail_page, render_repro_list_page,
};
use srx_web::{DOCUMENT_CSP, WebSecurityConfig, WebServer};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

fn sample_item(trace_id: &str) -> ReproInspectResp {
    ReproInspectResp {
        repro_id: [0xAB; 16],
        trace_id: trace_id.to_owned(),
        repo_id: "sharbh".to_owned(),
        linked_turn_id: [0x01; 16],
        tape_cas_blake3: [0x02; 32],
        outcome: ReproOutcome::TapeDiverged,
        scrub_mode: ScrubMode::PseudonymizedEphemeral,
        fidelity: FidelityBadge {
            captured_boundaries: vec!["http".to_owned()],
            stubbed_boundaries: vec!["tz:UTC".to_owned()],
            dropped_fields: 2,
            airgap_only: true,
        },
        divergence: Some(DivergencePoint {
            turn_seq: 0,
            span_key: "http.<script>alert(1)</script>".to_owned(),
            reason: "bad\u{202E}reason".to_owned(),
        }),
        proof_decayed: true,
        created_ns: 1_000,
    }
}

fn call(
    server: &Arc<WebServer>,
    addr: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> (u16, String, String) {
    let srv = Arc::clone(server);
    let h = std::thread::spawn(move || {
        let _ = srv.serve_once();
    });
    let mut s = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect: {e}"));
    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n");
    for (k, v) in headers {
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    if !body.is_empty() {
        req.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    req.push_str("Connection: close\r\n\r\n");
    req.push_str(body);
    s.write_all(req.as_bytes())
        .unwrap_or_else(|e| panic!("write: {e}"));
    let mut raw = Vec::new();
    let _ = s.read_to_end(&mut raw);
    let _ = h.join();
    let text = String::from_utf8_lossy(&raw).into_owned();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((text.as_str(), ""));
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|c| c.parse::<u16>().ok())
        .unwrap_or(0);
    (status, head.to_owned(), body.to_owned())
}

fn extract_form_value(html: &str, field: &str) -> Option<String> {
    let needle = format!("name=\"{field}\" value=\"");
    let (_, rest) = html.split_once(&needle)?;
    let (val, _) = rest.split_once('"')?;
    Some(val.to_owned())
}

#[test]
fn repro_ssr_renderers_escape_xss_and_bidi_with_zero_js() {
    let item = sample_item("<img src=x onerror=alert(1)>\u{202E}");
    let list_html = render_repro_list_page(&ReproListPageModel {
        items: vec![item.clone()],
        notice: Some("<b>ok</b>".to_owned()),
        read_only: false,
    });
    assert!(!list_html.contains("<script"));
    assert!(!list_html.contains("<img src=x"));
    assert!(!list_html.contains('\u{202E}'));
    assert!(list_html.contains("replay mismatch"));
    assert!(list_html.contains("assumption changed"));

    let detail_html = render_repro_detail_page(&ReproDetailPageModel {
        item,
        csrf_token: "csrf-tok-123".to_owned(),
        notice: None,
        read_only: false,
    });
    assert!(!detail_html.contains("<script>"));
    assert!(!detail_html.contains('\u{202E}'));
    assert!(detail_html.contains("Why Did It Not Fail?"));
    assert!(detail_html.contains("Run incident replay"));
}

#[test]
fn repro_web_routes_enforce_csp_auth_and_csrf() {
    let cfg = WebSecurityConfig {
        egress: EgressTier::AirgapLocal,
        ..WebSecurityConfig::default()
    };
    let srv = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind: {e}")));
    let addr = srv.local_addr();

    // 1. Unauthenticated GET /repro -> 401.
    let (st1, _h1, _b1) = call(&srv, addr, "GET", "/repro", &[], "");
    assert_eq!(st1, 401);

    // 2. Pair locally to obtain Operator session cookie.
    let (st_pair, _hp, bp) = call(
        &srv,
        addr,
        "POST",
        "/pair/local",
        &[("Content-Type", "application/x-www-form-urlencoded")],
        "role=Operator&label=repro-web-e2e",
    );
    assert_eq!(st_pair, 200);
    let tok = extract_form_value(&bp, "session_token")
        .unwrap_or_else(|| panic!("missing session_token"));
    let cookie_hdr = format!("srx_session={tok}");

    // 3. Authenticated GET /repro -> 200 with DOCUMENT_CSP (script-src 'none').
    let (st2, h2, b2) = call(&srv, addr, "GET", "/repro", &[("Cookie", &cookie_hdr)], "");
    assert_eq!(st2, 200);
    assert!(h2.contains(DOCUMENT_CSP));
    assert!(b2.contains("Incident Replays"));

    // 4. POST /repro/shadow without CSRF -> 403.
    let (st3, _h3, _b3) = call(
        &srv,
        addr,
        "POST",
        "/repro/shadow",
        &[
            ("Cookie", &cookie_hdr),
            ("Content-Type", "application/x-www-form-urlencoded"),
        ],
        "repro_id=abababababababababababababababab",
    );
    assert_eq!(st3, 403);

    // 5. POST /repro/<id>/run without CSRF -> 403.
    let (st4, _h4, _b4) = call(
        &srv,
        addr,
        "POST",
        "/repro/abababababababababababababababab/run",
        &[
            ("Cookie", &cookie_hdr),
            ("Content-Type", "application/x-www-form-urlencoded"),
        ],
        "repeat=3",
    );
    assert_eq!(st4, 403);
}
