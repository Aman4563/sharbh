//! Handshake authentication: capability-token digests, reconnect MAC, and CSPRNG nonces.

use std::collections::HashSet;

use srx_proto::{
    ClientHello, HandshakeAuth, ProtoVersion, Ready, ReconnectSecret, ServerHello, SocketPlane,
};
use srxd::DaemonRuntime;
use srxd::handshake::HandshakeAuthority;

fn hello(auth: HandshakeAuth) -> ClientHello {
    ClientHello {
        min_ver: ProtoVersion::CURRENT,
        max_ver: ProtoVersion::CURRENT,
        plane: SocketPlane::Client,
        client_nonce: [9u8; 32],
        client_caps: 0,
        auth,
    }
}

fn ready_for(sh: &ServerHello, mac: Option<[u8; 32]>) -> Ready {
    Ready {
        negotiated: sh.negotiated,
        reconnect_mac: mac,
    }
}

#[test]
fn registered_token_digest_is_accepted_and_revoked_digest_is_rejected() {
    let auth = HandshakeAuthority::new();
    let digest = HandshakeAuthority::token_digest(&[0x5Au8; 32]);
    auth.register_token_digest(digest)
        .unwrap_or_else(|e| panic!("register: {e}"));

    let h = hello(HandshakeAuth::CapabilityTokenDigest(digest));
    let (sh, _) =
        DaemonRuntime::handshake_with_authority(&h, DaemonRuntime::DAEMON_SUPPORTED_CAPS, &auth)
            .unwrap_or_else(|e| panic!("valid digest rejected: {e}"));
    assert!(!sh.requires_reconnect_mac);
    auth.verify_ready(&h, &sh, &ready_for(&sh, None))
        .unwrap_or_else(|e| panic!("ready rejected: {e}"));

    assert!(auth.revoke_token_digest(&digest).unwrap_or(false));
    assert!(
        DaemonRuntime::handshake_with_authority(&h, DaemonRuntime::DAEMON_SUPPORTED_CAPS, &auth)
            .is_err(),
        "revoked digest must be rejected"
    );
}

#[test]
fn wrong_or_unknown_token_digest_is_rejected() {
    let auth = HandshakeAuthority::new();
    auth.register_token_digest(HandshakeAuthority::token_digest(&[1u8; 32]))
        .unwrap_or_else(|e| panic!("register: {e}"));
    let wrong = hello(HandshakeAuth::CapabilityTokenDigest([2u8; 32]));
    assert!(
        DaemonRuntime::handshake_with_authority(
            &wrong,
            DaemonRuntime::DAEMON_SUPPORTED_CAPS,
            &auth
        )
        .is_err()
    );
    let zero = hello(HandshakeAuth::CapabilityTokenDigest([0u8; 32]));
    assert!(
        DaemonRuntime::handshake_with_authority(&zero, DaemonRuntime::DAEMON_SUPPORTED_CAPS, &auth)
            .is_err()
    );
}

#[test]
fn static_handshake_fails_closed_for_token_digest_and_reconnect() {
    let token = hello(HandshakeAuth::CapabilityTokenDigest([3u8; 32]));
    assert!(DaemonRuntime::handshake(&token).is_err());
    let reconnect = hello(HandshakeAuth::ReconnectChallenge);
    assert!(DaemonRuntime::handshake(&reconnect).is_err());
    // Same-UID peer-credential clients keep working.
    assert!(DaemonRuntime::handshake(&hello(HandshakeAuth::OsPeerCredOnly)).is_ok());
}

#[test]
fn reconnect_requires_valid_mac() {
    let auth = HandshakeAuthority::new();
    auth.set_reconnect_secret(ReconnectSecret::from_bytes([0x77u8; 32]))
        .unwrap_or_else(|e| panic!("set secret: {e}"));
    let h = hello(HandshakeAuth::ReconnectChallenge);
    let (sh, _) =
        DaemonRuntime::handshake_with_authority(&h, DaemonRuntime::DAEMON_SUPPORTED_CAPS, &auth)
            .unwrap_or_else(|e| panic!("reconnect hello rejected: {e}"));
    assert!(sh.requires_reconnect_mac, "reconnect must require a MAC");

    // Missing MAC.
    assert!(auth.verify_ready(&h, &sh, &ready_for(&sh, None)).is_err());
    // Invalid MAC.
    assert!(
        auth.verify_ready(&h, &sh, &ready_for(&sh, Some([0u8; 32])))
            .is_err()
    );
    // MAC under the wrong secret.
    let wrong = ReconnectSecret::from_bytes([0x78u8; 32])
        .compute_challenge_mac(&h.client_nonce, &sh.daemon_nonce)
        .unwrap_or_else(|e| panic!("mac: {e}"));
    assert!(
        auth.verify_ready(&h, &sh, &ready_for(&sh, Some(wrong)))
            .is_err()
    );
    // Valid MAC.
    let good = ReconnectSecret::from_bytes([0x77u8; 32])
        .compute_challenge_mac(&h.client_nonce, &sh.daemon_nonce)
        .unwrap_or_else(|e| panic!("mac: {e}"));
    auth.verify_ready(&h, &sh, &ready_for(&sh, Some(good)))
        .unwrap_or_else(|e| panic!("valid MAC rejected: {e}"));
}

#[test]
fn reconnect_without_configured_secret_is_rejected() {
    let auth = HandshakeAuthority::new();
    let h = hello(HandshakeAuth::ReconnectChallenge);
    assert!(
        DaemonRuntime::handshake_with_authority(&h, DaemonRuntime::DAEMON_SUPPORTED_CAPS, &auth)
            .is_err()
    );
}

#[test]
fn unexpected_mac_on_non_reconnect_ready_is_rejected() {
    let auth = HandshakeAuthority::new();
    let h = hello(HandshakeAuth::OsPeerCredOnly);
    let (sh, _) =
        DaemonRuntime::handshake_with_authority(&h, DaemonRuntime::DAEMON_SUPPORTED_CAPS, &auth)
            .unwrap_or_else(|e| panic!("peer-cred hello rejected: {e}"));
    assert!(!sh.requires_reconnect_mac);
    assert!(
        auth.verify_ready(&h, &sh, &ready_for(&sh, Some([1u8; 32])))
            .is_err()
    );
    let mut skew = ready_for(&sh, None);
    skew.negotiated = ProtoVersion { major: 0, minor: 0 };
    assert!(auth.verify_ready(&h, &sh, &skew).is_err());
}

#[test]
fn handshake_nonces_are_unique_across_many_handshakes() {
    let h = hello(HandshakeAuth::OsPeerCredOnly);
    let mut seen = HashSet::new();
    for _ in 0..256 {
        let (sh, _) = DaemonRuntime::handshake(&h).unwrap_or_else(|e| panic!("handshake: {e}"));
        assert_ne!(sh.daemon_nonce, [0u8; 32]);
        assert!(seen.insert(sh.daemon_nonce), "daemon nonce repeated");
    }
}

#[test]
fn runtime_authority_rejects_unregistered_digest_by_default() {
    let state_dir = std::env::temp_dir().join(format!("srxd-hs-{}", uuid_like()));
    let workspace = std::env::temp_dir().join(format!("srxd-hs-ws-{}", uuid_like()));
    let _ = std::fs::create_dir_all(&workspace);
    let rt = DaemonRuntime::open(srxd::DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))
    .unwrap_or_else(|e| panic!("open: {e}"));
    let h = hello(HandshakeAuth::CapabilityTokenDigest([4u8; 32]));
    assert!(rt.authenticate_handshake(&h).is_err());
    let digest = HandshakeAuthority::token_digest(&[4u8; 32]);
    rt.handshake_authority()
        .register_token_digest(digest)
        .unwrap_or_else(|e| panic!("register: {e}"));
    let ok = hello(HandshakeAuth::CapabilityTokenDigest(digest));
    assert!(rt.authenticate_handshake(&ok).is_ok());
    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);
}

fn uuid_like() -> String {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).unwrap_or_else(|e| panic!("rng: {e}"));
    b.iter().map(|x| format!("{x:02x}")).collect()
}
