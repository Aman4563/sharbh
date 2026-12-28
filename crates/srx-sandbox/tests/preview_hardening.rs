#![forbid(unsafe_code)]

//! Hardening tests for CSPRNG `forward_uuid` preview origins and anti-spoof header filters.

use srx_sandbox::{
    LoopbackPreviewProxy, PreviewProxy, PreviewRoute, SandboxError, generate_forward_uuid,
    strip_anti_spoof_headers,
};

#[test]
fn preview_origin_uses_csprng_forward_uuid_and_caps_label_at_63_chars()
-> Result<(), Box<dyn std::error::Error>> {
    let p1 = LoopbackPreviewProxy::try_new()?;
    let p2 = LoopbackPreviewProxy::try_new()?;
    let u1 = generate_forward_uuid()?;
    let u2 = generate_forward_uuid()?;
    assert_ne!(u1, [0u8; 16]);
    assert_ne!(u1, u2);

    let h1 = p1.format_loopback_host("feat-a", "wt-1", &u1);
    let h2 = p1.format_loopback_host("feat-a", "wt-1", &u2);
    let h_other_proxy = p2.format_loopback_host("feat-a", "wt-1", &u1);
    assert_ne!(h1, h2);
    assert_ne!(h1, h_other_proxy);
    assert!(LoopbackPreviewProxy::is_valid_flat_localhost(&h1));

    // Prefix is capped at 50 chars and trailing '-' is trimmed so label <= 63 chars.
    let slug_with_dash_at_50 = format!("{}-tail", "a".repeat(49));
    let long_host = p1.format_loopback_host(&slug_with_dash_at_50, "wt-long", &u1);
    let label = long_host
        .strip_suffix(".localhost")
        .ok_or("missing .localhost suffix")?;
    assert!(label.len() <= 63, "label len {} > 63: {label}", label.len());
    assert!(
        !label.contains("--"),
        "trailing dash was not trimmed: {label}"
    );
    assert!(LoopbackPreviewProxy::is_valid_flat_localhost(&long_host));

    // Zero forward_uuid must be rejected.
    let zero_host = p1.format_loopback_host("zero-slug", "wt-z", &[0u8; 16]);
    assert!(matches!(
        p1.register_route(
            &PreviewRoute {
                branch_slug: "zero-slug".to_owned(),
                worktree_id: "wt-z".to_owned(),
                forward_uuid: [0u8; 16],
                leased_port: 4901,
                loopback_host: zero_host,
                expires_ns: 2_000,
            },
            1_000,
        ),
        Err(SandboxError::PolicyDenied(_))
    ));

    // Mismatched loopback_host must be rejected.
    assert!(matches!(
        p1.register_route(
            &PreviewRoute {
                branch_slug: "mismatch".to_owned(),
                worktree_id: "wt-m".to_owned(),
                forward_uuid: u1,
                leased_port: 4902,
                loopback_host: h2,
                expires_ns: 2_000,
            },
            1_000,
        ),
        Err(SandboxError::PolicyDenied(_))
    ));

    // Cookie token binds to forward_uuid.
    p1.register_route(
        &PreviewRoute {
            branch_slug: "bind-a".to_owned(),
            worktree_id: "wt-bind".to_owned(),
            forward_uuid: u1,
            leased_port: 4903,
            loopback_host: p1.format_loopback_host("bind-a", "wt-bind", &u1),
            expires_ns: 2_000,
        },
        1_000,
    )?;
    let tok_u1 = p1
        .cookie_token_for("bind-a")
        .ok_or("missing cookie token for u1")?;
    p1.remove_route("bind-a")?;
    p1.register_route(
        &PreviewRoute {
            branch_slug: "bind-a".to_owned(),
            worktree_id: "wt-bind".to_owned(),
            forward_uuid: u2,
            leased_port: 4903,
            loopback_host: p1.format_loopback_host("bind-a", "wt-bind", &u2),
            expires_ns: 2_000,
        },
        1_000,
    )?;
    let tok_u2 = p1
        .cookie_token_for("bind-a")
        .ok_or("missing cookie token for u2")?;
    assert_ne!(tok_u1, tok_u2);
    Ok(())
}

#[test]
fn strip_anti_spoof_headers_removes_forwarded_and_service_worker_allowed() {
    let mut headers = vec![
        ("X-Forwarded-For".to_owned(), "1.2.3.4".to_owned()),
        ("X-Forwarded-Host".to_owned(), "evil.example".to_owned()),
        ("Forwarded".to_owned(), "for=1.2.3.4".to_owned()),
        ("Service-Worker-Allowed".to_owned(), "/".to_owned()),
        ("X-Srx-Policy-Applied".to_owned(), "1".to_owned()),
        ("Content-Type".to_owned(), "application/json".to_owned()),
    ];
    strip_anti_spoof_headers(&mut headers);
    assert_eq!(
        headers,
        vec![("Content-Type".to_owned(), "application/json".to_owned())]
    );
}
