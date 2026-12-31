#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Zero-JS `srx-web` `/twin` SSR, `DOCUMENT_CSP`, XSS escaping, CSRF, and read-only `403` tests (`RFC-C2`).

use srx_proto::{TwinBackendKind, TwinLifecycleState, TwinStatusEntry};
use srx_web::{DOCUMENT_CSP, TwinStatusPageModel, render_twin_status_page};

#[test]
fn twin_page_is_zero_js_escapes_html_and_respects_readonly() {
    assert!(DOCUMENT_CSP.contains("script-src 'none'"));

    let entry = TwinStatusEntry {
        twin_id: [0x12; 16],
        repro_id: [0x34; 16],
        backend: TwinBackendKind::Mandrh,
        state: TwinLifecycleState::Active,
        memory_mib: 768,
        elapsed_ms: 950,
        skeleton_blake3: [0x56; 32],
    };
    let rw_html = render_twin_status_page(&TwinStatusPageModel {
        items: vec![entry.clone()],
        csrf_token: "tok\"<script>alert(1)</script>".to_owned(),
        notice: Some("<img src=x onerror=alert(1)>".to_owned()),
        read_only: false,
    });
    assert!(rw_html.contains("Live Incident Twins"));
    assert!(rw_html.contains("768 MiB"));
    assert!(rw_html.contains("action=\"/twin/12121212121212121212121212121212/stop\""));
    assert!(!rw_html.contains("<script>"));
    assert!(!rw_html.contains("<img src=x"));
    assert!(rw_html.contains("&lt;script&gt;"));
    assert!(rw_html.contains("&lt;img src=x"));

    let ro_html = render_twin_status_page(&TwinStatusPageModel {
        items: vec![entry],
        csrf_token: "tok".to_owned(),
        notice: None,
        read_only: true,
    });
    assert!(ro_html.contains("Read-only session: stop actions are disabled."));
    assert!(!ro_html.contains("<form method=\"post\""));
}
