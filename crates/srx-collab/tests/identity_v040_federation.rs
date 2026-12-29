#![forbid(unsafe_code)]

use ed25519_dalek::{Signer, SigningKey};
use srx_collab::{
    IdentityError, enforce_min_envelope_ver, parse_and_validate_did_web,
    validate_rfc8628_device_auth, verify_oidc_jwt_with_jwks,
};
use srx_proto::{
    FederationKind, IdentityFailureCode, OidcDeviceAuthStart, VaultEpochHeader, VaultId,
};

fn base64url_nopad(input: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity((input.len() * 4).div_ceil(3));
    let mut i = 0;
    while i + 3 <= input.len() {
        let n =
            (u32::from(input[i]) << 16) | (u32::from(input[i + 1]) << 8) | u32::from(input[i + 2]);
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(T[((n >> 6) & 63) as usize] as char);
        out.push(T[(n & 63) as usize] as char);
        i += 3;
    }
    if i < input.len() {
        let rem = input.len() - i;
        let n = (u32::from(input[i]) << 16)
            | if rem == 2 {
                u32::from(input[i + 1]) << 8
            } else {
                0
            };
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        if rem == 2 {
            out.push(T[((n >> 6) & 63) as usize] as char);
        }
    }
    out
}

fn sign_jwt(sk: &SigningKey, alg: &str, kid: &str, claims: &serde_json::Value) -> String {
    let header = serde_json::json!({ "alg": alg, "typ": "JWT", "kid": kid });
    let h = base64url_nopad(header.to_string().as_bytes());
    let p = base64url_nopad(claims.to_string().as_bytes());
    let signing_input = format!("{h}.{p}");
    let sig = sk.sign(signing_input.as_bytes()).to_bytes();
    format!("{signing_input}.{}", base64url_nopad(&sig))
}

fn jwks_for(sk: &SigningKey, kid: &str) -> String {
    let pk = sk.verifying_key().to_bytes();
    serde_json::json!({
        "keys": [{
            "kty": "OKP",
            "crv": "Ed25519",
            "use": "sig",
            "kid": kid,
            "x": base64url_nopad(&pk),
        }]
    })
    .to_string()
}

#[test]
fn did_web_and_rfc8628_validation() {
    assert_eq!(
        parse_and_validate_did_web("did:web:idp.example.com").ok(),
        Some("https://idp.example.com/.well-known/did.json".to_owned())
    );
    assert_eq!(
        parse_and_validate_did_web("did:web:idp.example.com:orgs:eng").ok(),
        Some("https://idp.example.com/orgs/eng/did.json".to_owned())
    );
    for bad in [
        "",
        "did:key:z123",
        "did:web:127.0.0.1",
        "did:web:0x7f.0.0.1",
        "did:web:0177.0.0.1",
        "did:web:127.0.0.0x1",
        "did:web:bad..example.com",
        "did:web:a b.example.com",
        "did:web:localhost",
        "did:web:host.local",
        "did:web:idp.example.com:..",
        "did:web:idp.example.com:%2e%2e",
        "did:web:idp.example.com:%00",
        "did:web:idp.example.com:%5cadmin",
        "did:web:idp.example.com:%252e",
        "did:web:idp.example.com/evil",
        "did:web:idp.example.com?x=1",
        "did:web:idp.example.com\u{202E}",
    ] {
        assert!(
            matches!(
                parse_and_validate_did_web(bad),
                Err(IdentityError::Failure(
                    IdentityFailureCode::FederationTokenInvalid,
                    _
                ))
            ),
            "expected invalid did:web rejected: {bad}"
        );
    }

    let ok_start = OidcDeviceAuthStart {
        device_code: "dev-123".to_owned(),
        user_code: "ABCD-EFGH".to_owned(),
        verification_uri: "https://idp.example.com/device".to_owned(),
        expires_in_secs: 600,
        interval_secs: 5,
    };
    assert!(validate_rfc8628_device_auth(&ok_start).is_ok());

    let mut bad_scheme = ok_start.clone();
    bad_scheme.verification_uri = "http://idp.example.com/device".to_owned();
    assert!(validate_rfc8628_device_auth(&bad_scheme).is_err());

    for bad_uri in [
        "https://idp.example.com/%00",
        "https://idp.example.com/%0d%0a",
        "https://idp.example.com/%5cadmin",
        "https://idp.example.com/%252e",
        "https://idp.example.com/%3fq=1",
        "https://idp.example.com/%23frag",
        "https://idp.example.com/%40user",
    ] {
        let mut bad_enc = ok_start.clone();
        bad_enc.verification_uri = bad_uri.to_owned();
        assert!(
            validate_rfc8628_device_auth(&bad_enc).is_err(),
            "expected RFC 8628 rejection for {bad_uri}"
        );
    }

    let mut bad_interval = ok_start;
    bad_interval.interval_secs = 2;
    assert!(validate_rfc8628_device_auth(&bad_interval).is_err());
}

#[test]
fn oidc_jwks_eddsa_verification_and_anti_downgrade() {
    let sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let other_sk = SigningKey::from_bytes(&[0x43u8; 32]);
    let jwks = jwks_for(&sk, "k1");
    let now = 1_700_000_000i64;
    let claims = serde_json::json!({
        "iss": "https://idp.example.com",
        "sub": "alice",
        "aud": ["sharbh-cli", "other"],
        "iat": now - 10,
        "nbf": now - 10,
        "exp": now + 600,
    });

    let valid_jwt = sign_jwt(&sk, "EdDSA", "k1", &claims);
    let rec = verify_oidc_jwt_with_jwks(
        &valid_jwt,
        &jwks,
        "https://idp.example.com",
        "sharbh-cli",
        Some("did:web:idp.example.com"),
        now,
    )
    .unwrap_or_else(|e| panic!("expected valid jwt: {e}"));
    assert_eq!(rec.kind, FederationKind::DidWeb);
    assert_eq!(rec.subject, "alice");
    assert_eq!(rec.jwks_kid, "k1");
    assert_eq!(rec.attestation_id_hex.len(), 64);

    // Reject alg:none, wrong kid, wrong signer, expired, wrong iss/aud, did:web host mismatch.
    let none_jwt = sign_jwt(&sk, "none", "k1", &claims);
    assert!(
        verify_oidc_jwt_with_jwks(
            &none_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    let wrong_kid = sign_jwt(&sk, "EdDSA", "k2", &claims);
    assert!(
        verify_oidc_jwt_with_jwks(
            &wrong_kid,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    let wrong_sig = sign_jwt(&other_sk, "EdDSA", "k1", &claims);
    assert!(
        verify_oidc_jwt_with_jwks(
            &wrong_sig,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now + 601
        )
        .is_err()
    );
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &jwks,
            "https://other.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &jwks,
            "https://idp.example.com",
            "wrong-aud",
            None,
            now
        )
        .is_err()
    );
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            Some("did:web:evil.example.com"),
            now
        )
        .is_err()
    );

    // Reject hex/octal IPv4 and malformed issuer hosts.
    for bad_iss in [
        "https://0x7f.0.0.1",
        "https://127.0.0.0x1",
        "https://bad..example.com",
        "https://a b.example.com",
    ] {
        let iss_claims = serde_json::json!({
            "iss": bad_iss,
            "sub": "alice",
            "aud": "sharbh-cli",
            "iat": now - 10,
            "exp": now + 600,
        });
        let iss_jwt = sign_jwt(&sk, "EdDSA", "k1", &iss_claims);
        assert!(
            verify_oidc_jwt_with_jwks(&iss_jwt, &jwks, bad_iss, "sharbh-cli", None, now).is_err(),
            "expected issuer rejected: {bad_iss}"
        );
    }

    // Reject non-integer nbf claim and exp <= iat.
    let bad_nbf = serde_json::json!({
        "iss": "https://idp.example.com",
        "sub": "alice",
        "aud": "sharbh-cli",
        "iat": now - 10,
        "nbf": "9999999999",
        "exp": now + 600,
    });
    let bad_nbf_jwt = sign_jwt(&sk, "EdDSA", "k1", &bad_nbf);
    assert!(
        verify_oidc_jwt_with_jwks(
            &bad_nbf_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    let bad_exp = serde_json::json!({
        "iss": "https://idp.example.com",
        "sub": "alice",
        "aud": "sharbh-cli",
        "iat": now + 10,
        "exp": now + 10,
    });
    let bad_exp_jwt = sign_jwt(&sk, "EdDSA", "k1", &bad_exp);
    assert!(
        verify_oidc_jwt_with_jwks(
            &bad_exp_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    // Anti-downgrade guard.
    let v1_header = VaultEpochHeader {
        srx_id: [1u8; 32],
        vault_id: VaultId::Secrets,
        vault_epoch: 1,
        envelope_ver: 1,
        writer_node_id: [2u8; 32],
        writer_sig: [0u8; 64],
        stanzas: Vec::new(),
    };
    assert!(enforce_min_envelope_ver(&v1_header, 1).is_ok());
    assert!(matches!(
        enforce_min_envelope_ver(&v1_header, 2),
        Err(IdentityError::Failure(
            IdentityFailureCode::EnvelopeDowngradeRejected,
            _
        ))
    ));
}

#[cfg(feature = "identity-pqc")]
#[test]
fn xwing_v2_envelope_roundtrip_or_fail_closed_without_archive() {
    use srx_collab::{
        derive_recovery_xwing_keypair, open_vault_snapshot_v2_xwing, seal_vault_snapshot_v2_xwing,
    };
    use srx_proto::{DeviceCert, SignerRole, SurfaceKind, VAULT_MASK_ALL_V030};

    let seed = [0x77u8; 32];
    if !srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        eprintln!("skipping live X-Wing v2 envelope test: srx-pqc-sys archive is not linked");
        assert!(derive_recovery_xwing_keypair(&seed).is_err());
        return;
    }

    let kp = derive_recovery_xwing_keypair(&seed)
        .unwrap_or_else(|e| panic!("derive xwing keypair: {e}"));
    let kp2 = derive_recovery_xwing_keypair(&seed)
        .unwrap_or_else(|e| panic!("deterministic xwing keypair: {e}"));
    assert_eq!(kp.public_key_bytes(), kp2.public_key_bytes());
    assert_eq!(kp.public_key_bytes().len(), 1216);

    let wrong_kp = derive_recovery_xwing_keypair(&[0x78u8; 32])
        .unwrap_or_else(|e| panic!("derive wrong xwing keypair: {e}"));

    let writer_sk = SigningKey::from_bytes(&[0x22u8; 32]);
    let srx_id = [0x11u8; 32];
    let cert = DeviceCert {
        srx_id,
        node_id: writer_sk.verifying_key().to_bytes(),
        device_label: "Desk".to_owned(),
        surface_kind: SurfaceKind::DesktopGui,
        vault_mask: VAULT_MASK_ALL_V030,
        role: SignerRole::Operational,
        issued_entry_hash: [0x33u8; 32],
    };
    let recipient_id = [0x44u8; 32];
    let plaintext = b"quantum-safe vault payload";
    let env = seal_vault_snapshot_v2_xwing(
        srx_id,
        VaultId::Secrets,
        1,
        &cert,
        &writer_sk,
        &[(recipient_id, kp.public_key_bytes())],
        plaintext,
    )
    .unwrap_or_else(|e| panic!("seal v2 xwing: {e}"));
    assert_eq!(env.header.envelope_ver, 2);
    assert_eq!(env.header.stanzas[0].encap_pk.len(), 1120);

    let opened = open_vault_snapshot_v2_xwing(&env, &cert, recipient_id, &kp, 1, 2)
        .unwrap_or_else(|e| panic!("open v2 xwing: {e}"));
    assert_eq!(opened, plaintext);

    assert!(open_vault_snapshot_v2_xwing(&env, &cert, recipient_id, &wrong_kp, 1, 2).is_err());
    assert!(open_vault_snapshot_v2_xwing(&env, &cert, recipient_id, &kp, 2, 2).is_err());
}

#[cfg(feature = "identity-sync")]
#[test]
fn oidc_jwks_es256_p256_verifies_and_rejects_alg_confusion_and_bad_keys() {
    use ring::rand::SystemRandom;
    use ring::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair};

    let rng = SystemRandom::new();
    let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng)
        .unwrap_or_else(|e| panic!("generate p256 keypair: {e}"));
    let kp = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.as_ref(), &rng)
        .unwrap_or_else(|e| panic!("load p256 keypair: {e}"));
    let pub_bytes = kp.public_key().as_ref();
    assert_eq!(pub_bytes.len(), 65);
    assert_eq!(pub_bytes[0], 0x04);
    let x_b64 = base64url_nopad(&pub_bytes[1..33]);
    let y_b64 = base64url_nopad(&pub_bytes[33..65]);

    let jwks = serde_json::json!({
        "keys": [{
            "kty": "EC",
            "crv": "P-256",
            "use": "sig",
            "alg": "ES256",
            "kid": "es-k1",
            "x": x_b64,
            "y": y_b64,
        }]
    })
    .to_string();

    let now = 1_700_000_000i64;
    let claims = serde_json::json!({
        "iss": "https://idp.example.com",
        "sub": "bob",
        "aud": "sharbh-cli",
        "iat": now - 10,
        "exp": now + 600,
    });
    let sign_es256 = |alg: &str, kid: &str, body: &serde_json::Value| -> String {
        let header = serde_json::json!({ "alg": alg, "typ": "JWT", "kid": kid });
        let h = base64url_nopad(header.to_string().as_bytes());
        let p = base64url_nopad(body.to_string().as_bytes());
        let input = format!("{h}.{p}");
        let sig = kp
            .sign(&rng, input.as_bytes())
            .unwrap_or_else(|e| panic!("sign es256: {e}"));
        format!("{input}.{}", base64url_nopad(sig.as_ref()))
    };

    let valid_jwt = sign_es256("ES256", "es-k1", &claims);
    let rec = verify_oidc_jwt_with_jwks(
        &valid_jwt,
        &jwks,
        "https://idp.example.com",
        "sharbh-cli",
        None,
        now,
    )
    .unwrap_or_else(|e| panic!("expected valid ES256 jwt: {e}"));
    assert_eq!(rec.kind, FederationKind::OidcJwks);
    assert_eq!(rec.subject, "bob");
    assert_eq!(rec.jwks_kid, "es-k1");

    let did_rec = verify_oidc_jwt_with_jwks(
        &valid_jwt,
        &jwks,
        "https://idp.example.com",
        "sharbh-cli",
        Some("did:web:idp.example.com"),
        now,
    )
    .unwrap_or_else(|e| panic!("expected valid ES256 did:web jwt: {e}"));
    assert_eq!(did_rec.kind, FederationKind::DidWeb);

    // Tampered signature must fail.
    let mut parts: Vec<&str> = valid_jwt.split('.').collect();
    let mut bad_sig = parts[2].as_bytes().to_vec();
    bad_sig[0] = if bad_sig[0] == b'A' { b'B' } else { b'A' };
    let bad_sig_str = String::from_utf8(bad_sig).unwrap_or_default();
    parts[2] = &bad_sig_str;
    let tampered = parts.join(".");
    assert!(matches!(
        verify_oidc_jwt_with_jwks(
            &tampered,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        ),
        Err(IdentityError::Failure(
            IdentityFailureCode::FederationTokenInvalid,
            _
        ))
    ));

    // Reject alg confusion: EdDSA against EC key, ES256 against OKP key, mismatched JWK alg.
    let eddsa_jwt = sign_es256("EdDSA", "es-k1", &claims);
    assert!(
        verify_oidc_jwt_with_jwks(
            &eddsa_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    let okp_sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let okp_jwks = jwks_for(&okp_sk, "es-k1");
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &okp_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    let wrong_jwk_alg = serde_json::json!({
        "keys": [{
            "kty": "EC",
            "crv": "P-256",
            "use": "sig",
            "alg": "EdDSA",
            "kid": "es-k1",
            "x": x_b64,
            "y": y_b64,
        }]
    })
    .to_string();
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &wrong_jwk_alg,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    let p384_jwks = serde_json::json!({
        "keys": [{
            "kty": "EC",
            "crv": "P-384",
            "use": "sig",
            "kid": "es-k1",
            "x": x_b64,
            "y": y_b64,
        }]
    })
    .to_string();
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &p384_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    let short_y_jwks = serde_json::json!({
        "keys": [{
            "kty": "EC",
            "crv": "P-256",
            "use": "sig",
            "kid": "es-k1",
            "x": x_b64,
            "y": base64url_nopad(&pub_bytes[33..64]),
        }]
    })
    .to_string();
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &short_y_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    for bad_alg in ["none", "HS256"] {
        let bad_jwt = sign_es256(bad_alg, "es-k1", &claims);
        assert!(
            verify_oidc_jwt_with_jwks(
                &bad_jwt,
                &jwks,
                "https://idp.example.com",
                "sharbh-cli",
                None,
                now
            )
            .is_err(),
            "expected alg rejected: {bad_alg}"
        );
    }
}

#[test]
fn oidc_did_web_rfc8628_and_xwing_v2_hardening() {
    let sk = SigningKey::from_bytes(&[0x51u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let jwks = jwks_for(&sk, "k1");
    let now = 1_700_000_000i64;
    let base_claims = || {
        serde_json::json!({
            "iss": "https://idp.example.com",
            "sub": "alice",
            "aud": "sharbh-cli",
            "iat": now - 10,
            "nbf": now - 10,
            "exp": now + 600,
        })
    };

    for ch in ['\u{3164}', '\u{E0001}', '\u{FFF9}'] {
        assert!(parse_and_validate_did_web(&format!("did:web:idp.example.com:u{ch}")).is_err());
        let bad_dev = OidcDeviceAuthStart {
            device_code: format!("dev{ch}1"),
            user_code: "ABCD-EFGH".to_owned(),
            verification_uri: "https://idp.example.com/device".to_owned(),
            expires_in_secs: 600,
            interval_secs: 5,
        };
        assert!(validate_rfc8628_device_auth(&bad_dev).is_err());
        let bad_user = OidcDeviceAuthStart {
            device_code: "dev-1".to_owned(),
            user_code: format!("AB{ch}CD"),
            verification_uri: "https://idp.example.com/device".to_owned(),
            expires_in_secs: 600,
            interval_secs: 5,
        };
        assert!(validate_rfc8628_device_auth(&bad_user).is_err());

        let bad_kid = format!("k{ch}1");
        let bad_jwks = jwks_for(&sk, &bad_kid);
        let jwt = sign_jwt(&sk, "EdDSA", &bad_kid, &base_claims());
        assert!(
            verify_oidc_jwt_with_jwks(
                &jwt,
                &bad_jwks,
                "https://idp.example.com",
                "sharbh-cli",
                None,
                now
            )
            .is_err()
        );
        let mut sub_claims = base_claims();
        sub_claims["sub"] = serde_json::json!(format!("alice{ch}"));
        let jwt_sub = sign_jwt(&sk, "EdDSA", "k1", &sub_claims);
        assert!(
            verify_oidc_jwt_with_jwks(
                &jwt_sub,
                &jwks,
                "https://idp.example.com",
                "sharbh-cli",
                None,
                now
            )
            .is_err()
        );
        let aud = format!("sharbh{ch}cli");
        let mut aud_claims = base_claims();
        aud_claims["aud"] = serde_json::json!(aud);
        let jwt_aud = sign_jwt(&sk, "EdDSA", "k1", &aud_claims);
        assert!(
            verify_oidc_jwt_with_jwks(&jwt_aud, &jwks, "https://idp.example.com", &aud, None, now)
                .is_err()
        );
    }

    assert!(parse_and_validate_did_web("did:web:idp.example.com.").is_err());
    assert!(parse_and_validate_did_web("did:web:idp.example.com:a b").is_err());
    for bad_uri in [
        "https://idp.example.com./device",
        "https://idp.example.com/auth/../admin",
        "https://idp.example.com/%2e%2e/x",
        "https://idp.example.com//double",
        "https://idp.example.com/a b",
    ] {
        let s = OidcDeviceAuthStart {
            device_code: "dev-1".to_owned(),
            user_code: "ABCD-EFGH".to_owned(),
            verification_uri: bad_uri.to_owned(),
            expires_in_secs: 600,
            interval_secs: 5,
        };
        assert!(
            validate_rfc8628_device_auth(&s).is_err(),
            "expected bad URI rejected: {bad_uri}"
        );
    }
    for (dev, user, interval) in [
        (" dev-1", "ABCD", 5),
        ("dev-1 ", "ABCD", 5),
        ("dev-1", " ABCD", 5),
        ("dev-1", "ABCD ", 5),
        ("dev-1", "ABCD", 61),
    ] {
        let s = OidcDeviceAuthStart {
            device_code: dev.to_owned(),
            user_code: user.to_owned(),
            verification_uri: "https://idp.example.com/device".to_owned(),
            expires_in_secs: 600,
            interval_secs: interval,
        };
        assert!(validate_rfc8628_device_auth(&s).is_err());
    }

    // RFC 7515 crit header rejected.
    let crit_hdr = serde_json::json!({
        "alg": "EdDSA",
        "typ": "JWT",
        "kid": "k1",
        "crit": ["exp"],
    });
    let h = base64url_nopad(crit_hdr.to_string().as_bytes());
    let p = base64url_nopad(base_claims().to_string().as_bytes());
    let si = format!("{h}.{p}");
    let sig = sk.sign(si.as_bytes()).to_bytes();
    let crit_jwt = format!("{si}.{}", base64url_nopad(&sig));
    assert!(
        verify_oidc_jwt_with_jwks(
            &crit_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    // Untrimmed and oversized kid rejected.
    for bad_kid in [" k1", "k1 ", &"k".repeat(257)] {
        let bad_jwks = jwks_for(&sk, bad_kid);
        let jwt = sign_jwt(&sk, "EdDSA", bad_kid, &base_claims());
        assert!(
            verify_oidc_jwt_with_jwks(
                &jwt,
                &bad_jwks,
                "https://idp.example.com",
                "sharbh-cli",
                None,
                now
            )
            .is_err()
        );
    }

    // Duplicate kid in JWKS rejected.
    let dup_jwks = serde_json::json!({
        "keys": [
            { "kty": "OKP", "crv": "Ed25519", "use": "sig", "kid": "k1", "x": base64url_nopad(&pk) },
            { "kty": "OKP", "crv": "Ed25519", "use": "sig", "kid": "k1", "x": base64url_nopad(&pk) },
        ]
    })
    .to_string();
    let valid_jwt = sign_jwt(&sk, "EdDSA", "k1", &base_claims());
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &dup_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    // JWK alg mismatch rejected.
    let bad_alg_jwks = serde_json::json!({
        "keys": [
            { "kty": "OKP", "crv": "Ed25519", "use": "sig", "alg": "RS256", "kid": "k1", "x": base64url_nopad(&pk) },
        ]
    })
    .to_string();
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &bad_alg_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    // Untrimmed/oversized sub and invalid timestamps rejected.
    for bad_sub in [" alice", "alice ", &"a".repeat(257)] {
        let mut c = base_claims();
        c["sub"] = serde_json::json!(bad_sub);
        let jwt = sign_jwt(&sk, "EdDSA", "k1", &c);
        assert!(
            verify_oidc_jwt_with_jwks(
                &jwt,
                &jwks,
                "https://idp.example.com",
                "sharbh-cli",
                None,
                now
            )
            .is_err()
        );
    }
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            0
        )
        .is_err()
    );
    for (iat, nbf, exp) in [
        (0i64, Some(now - 10), now + 600),
        (now - 10, Some(0), now + 600),
        (now - 10, Some(now + 700), now + 600),
        (now - 10, None, i64::MAX),
    ] {
        let mut c = serde_json::json!({
            "iss": "https://idp.example.com",
            "sub": "alice",
            "aud": "sharbh-cli",
            "iat": iat,
            "exp": exp,
        });
        if let Some(n) = nbf {
            c["nbf"] = serde_json::json!(n);
        }
        let jwt = sign_jwt(&sk, "EdDSA", "k1", &c);
        assert!(
            verify_oidc_jwt_with_jwks(
                &jwt,
                &jwks,
                "https://idp.example.com",
                "sharbh-cli",
                None,
                now
            )
            .is_err()
        );
    }

    #[cfg(feature = "identity-pqc")]
    {
        use srx_collab::{
            MAX_VAULT_SNAPSHOT_BYTES, VaultCipherEnvelope, X25519Key, XWingKeypair,
            open_vault_snapshot_v2_xwing, seal_vault_snapshot_v2_xwing,
        };
        use srx_proto::{
            DeviceCert, RecipientStanza, SignerRole, SurfaceKind, VAULT_MASK_ALL_V030,
        };
        use zeroize::Zeroizing;

        let writer_sk = SigningKey::from_bytes(&[0x61u8; 32]);
        let srx_id = [0x12u8; 32];
        let mut cert = DeviceCert {
            srx_id,
            node_id: writer_sk.verifying_key().to_bytes(),
            device_label: "Desk".to_owned(),
            surface_kind: SurfaceKind::DesktopGui,
            vault_mask: VAULT_MASK_ALL_V030,
            role: SignerRole::Operational,
            issued_entry_hash: [0x34u8; 32],
        };
        let recipient_id = [0x45u8; 32];
        let dummy_pk = vec![0u8; 1216];

        assert!(
            seal_vault_snapshot_v2_xwing(
                [0u8; 32],
                VaultId::Secrets,
                1,
                &cert,
                &writer_sk,
                &[(recipient_id, dummy_pk.clone())],
                b"ok"
            )
            .is_err()
        );
        assert!(
            seal_vault_snapshot_v2_xwing(
                srx_id,
                VaultId::Secrets,
                0,
                &cert,
                &writer_sk,
                &[(recipient_id, dummy_pk.clone())],
                b"ok"
            )
            .is_err()
        );
        cert.vault_mask = 0;
        assert!(
            seal_vault_snapshot_v2_xwing(
                srx_id,
                VaultId::Secrets,
                1,
                &cert,
                &writer_sk,
                &[(recipient_id, dummy_pk)],
                b"ok"
            )
            .is_err()
        );
        cert.vault_mask = VAULT_MASK_ALL_V030;

        let kp = XWingKeypair {
            mlkem_ek: Vec::new(),
            mlkem_dk: Zeroizing::new(Vec::new()),
            x25519: X25519Key::from_secret_bytes([0x55u8; 32]),
        };
        let stanza = RecipientStanza {
            recipient_id,
            encap_pk: vec![0u8; 1120],
            wrapped_dek: vec![0u8; 60],
        };
        let make_env = |ver: u16, stanzas: Vec<RecipientStanza>, ct: Vec<u8>| VaultCipherEnvelope {
            header: VaultEpochHeader {
                srx_id,
                vault_id: VaultId::Secrets,
                vault_epoch: 1,
                envelope_ver: ver,
                writer_node_id: cert.node_id,
                writer_sig: [0u8; 64],
                stanzas,
            },
            nonce: [0u8; 12],
            ciphertext: ct,
        };
        // Future unknown envelope_ver rejected.
        let future_env = make_env(3, vec![stanza.clone()], vec![0u8; 32]);
        assert!(matches!(
            open_vault_snapshot_v2_xwing(&future_env, &cert, recipient_id, &kp, 1, 2),
            Err(IdentityError::InvalidInput(_))
        ));
        // Truncated and oversized ciphertexts rejected.
        let short_env = make_env(2, vec![stanza.clone()], vec![0u8; 15]);
        assert!(open_vault_snapshot_v2_xwing(&short_env, &cert, recipient_id, &kp, 1, 2).is_err());
        let big_env = make_env(
            2,
            vec![stanza.clone()],
            vec![0u8; MAX_VAULT_SNAPSHOT_BYTES + 17],
        );
        assert!(open_vault_snapshot_v2_xwing(&big_env, &cert, recipient_id, &kp, 1, 2).is_err());
        // Zero recipient_id and duplicate recipient stanza rejected.
        let mut zero_stanza = stanza.clone();
        zero_stanza.recipient_id = [0u8; 32];
        let zero_env = make_env(2, vec![zero_stanza], vec![0u8; 32]);
        assert!(open_vault_snapshot_v2_xwing(&zero_env, &cert, recipient_id, &kp, 1, 2).is_err());
        let dup_env = make_env(2, vec![stanza.clone(), stanza.clone()], vec![0u8; 32]);
        assert!(open_vault_snapshot_v2_xwing(&dup_env, &cert, recipient_id, &kp, 1, 2).is_err());

        // All-zero X-Wing recipient key components rejected on seal.
        let mut zero_pk_x = vec![0x42u8; 1216];
        zero_pk_x[1184..].fill(0);
        let mut zero_ek = vec![0u8; 1216];
        zero_ek[1184..].fill(0x42);
        for bad_pk in [vec![0u8; 1216], zero_pk_x, zero_ek] {
            assert!(matches!(
                seal_vault_snapshot_v2_xwing(
                    srx_id,
                    VaultId::Secrets,
                    1,
                    &cert,
                    &writer_sk,
                    &[(recipient_id, bad_pk)],
                    b"ok"
                ),
                Err(IdentityError::InvalidInput(_))
            ));
        }

        // All-zero ct_x or ct_m rejected on open even with a valid writer signature.
        let mut zero_ct_x = stanza.clone();
        zero_ct_x.encap_pk = vec![0x42u8; 1120];
        zero_ct_x.encap_pk[1088..].fill(0);
        let mut zero_ct_m = stanza;
        zero_ct_m.encap_pk = vec![0u8; 1120];
        zero_ct_m.encap_pk[1088..].fill(0x42);
        for bad_stanza in [zero_ct_x, zero_ct_m] {
            let mut env = make_env(2, vec![bad_stanza], vec![0u8; 32]);
            srx_collab::sign_vault_header(&mut env.header, &writer_sk);
            assert!(matches!(
                open_vault_snapshot_v2_xwing(&env, &cert, recipient_id, &kp, 1, 2),
                Err(IdentityError::Failure(
                    IdentityFailureCode::AeadTagMismatch,
                    _
                ))
            ));
        }
    }
}

// Throwaway test-only 2048-bit RSA PKCS#1 DER key for RS256 unit tests.
#[cfg(feature = "identity-sync")]
const TEST_RSA_2048_PKCS1_DER_HEX: &str = concat!(
    "308204a20201000282010100991fd06227b27ca3fe71a651667f8821bc27681ecc76b9823e042d11d8f2d2e7d700b636",
    "c15ced44596518abd02b881768abecb084592802c3dee241723940abeca2d04413919129c0d180688328143419b9c3ef",
    "42ae9800b9e2c80f4cb6729148f4d191b0e0d16285422019cbb363e5cab48b63680952c07bc8f136cc58831a0fb279c7",
    "f5f1848e5ad80d718b8184248bac729c511fd1bc29efbfbfae9eb0a484b0638e9e80480355830f0b5baf7fd71f57b5a2",
    "181b8f4394587a5a93e157ee7359621140f88d018fdfafb1d40dac169ff1b7d6b60b7a16b0244fa2501915d66f7fb8e7",
    "51ffd2320b68dde817dcd00103950ea21afc5fac9a3923f342ed7421020301000102820100010e8e27f9f17fc3660084",
    "cf05051651c7f45701f7694e5dcec31a9ddd4077ccda82b51495ab12dc28e8760e2186b0b970a32c795f6b24c7e2c589",
    "6192ec959204dfc4238ed05a0f240c8e1fffdfbe9bf41d8073b34dc9db74c252f280160b9e6316dad21af017a1e01cea",
    "6478851ec8643e1b6ed935f9ede82ccfe00ff30071f7dce8e2e266db2bc03760fada6601169edb7c61fa839cc24d37be",
    "67f79917cf7a6fc66efe8f56f0764968a6c93f5c06d4266b22f4a193566ed1db4819b8a9db19905e3f28c4bf9861be94",
    "55e3207ac69720ccbc69a5c1084cf1c906fd57b7f573156ce3651160cdcee97d447edd6bd8d8f23a202bba9d3e229b50",
    "be012f252d02818100d4f4ee02e1e7e3f3cebb0f62fa5c3dd838080c596e7f0c96f5ab4d642c872dcd3e8156640edc77",
    "eb10db1146f02b87cf25ad3e353ee85d3202ff065405fc3da2a073244f683e80755f69b3ee5cbd1af092b973555d445f",
    "a49c7242895db2f9b320b29c56534d87967ef8098bd1caf603cf44fa49f4594b7cc1733cdf4ceb541b02818100b812f5",
    "57afa21c649000651e3316d9a89ba59589e06835710e2253347479913b7f33a70c31200a4fcadc485ce852027d376755",
    "41970f5e95e9797772157af14dd99d571d85c5ba6918b674fdafb3da4e49eef5875af27c5326b3633ffa1c2d35c588a5",
    "a10e1b10c658345c0266909981c1317a2df9abc5d987962a3ed396c4730281802dc21b4a5f443684f2ccdaf787983e69",
    "b1507966d60952a9354c83aa9caec736acd199c09238e9438731ab3ab4ec85980b1e78997454f58183874cd2cd1e7017",
    "fba6020d55f6e81f504b24307998e0ab04bbf87e453625def706ce293a0af5007a6c268f9e02b0b9b3ba944288e7b589",
    "080668496fc9a820bc688891eab33e3502818020fcfccd0f23cd54d45dcdc160c48a9365f981d828c8643373a6012558",
    "6e64f1b5b52b0dcb4c03ad131cf136fd479d3c958e46402ff3482f339d5a23aee7ce90f61bf57dcbf88894c72203cb67",
    "0ea363fe69fdc4992ef5caed179f04db2ceb8944725dc48443a378f85bc1d5884e07c4b23bccbaaa90f72f29d66691c5",
    "d7b2330281801cd55b308cae52deb50902d07997620f239a07c6d79eb80869f33417e21017c2dddf88dc96a58aa24289",
    "df07fd38afb45d46afde4a69a31dc66eb46d73ff6e86f3701ba3d139819b30af2ae1ca8bc8df3d631a364ac59e30feaf",
    "de1f7de5c6638c0a2ada2c1c7274c9d182de54e5422e636bb235e2e6a6eee2ef9a4ceb5bf38b"
);

#[cfg(feature = "identity-sync")]
fn decode_hex_bytes(hex: &str) -> Vec<u8> {
    let bytes = hex.as_bytes();
    assert_eq!(bytes.len() % 2, 0);
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.as_chunks::<2>().0 {
        let s = std::str::from_utf8(pair).unwrap_or_else(|e| panic!("hex utf8: {e}"));
        out.push(u8::from_str_radix(s, 16).unwrap_or_else(|e| panic!("hex byte: {e}")));
    }
    out
}

#[cfg(feature = "identity-sync")]
#[test]
fn oidc_jwks_rs256_verification_and_rejections() {
    use ring::rand::SystemRandom;
    use ring::rsa::{KeyPair as RsaKeyPair, PublicKeyComponents};
    use ring::signature::RSA_PKCS1_SHA256;

    let der = decode_hex_bytes(TEST_RSA_2048_PKCS1_DER_HEX);
    let kp = RsaKeyPair::from_der(&der).unwrap_or_else(|e| panic!("load rsa keypair: {e}"));
    let comps = PublicKeyComponents::<Vec<u8>>::from(kp.public());
    let n_b64 = base64url_nopad(&comps.n);
    let e_b64 = base64url_nopad(&comps.e);
    let rng = SystemRandom::new();

    let jwks = serde_json::json!({
        "keys": [{
            "kty": "RSA",
            "use": "sig",
            "alg": "RS256",
            "kid": "rsa-k1",
            "n": n_b64,
            "e": e_b64,
        }]
    })
    .to_string();

    let now = 1_700_000_000i64;
    let claims = serde_json::json!({
        "iss": "https://idp.example.com",
        "sub": "carol-rsa",
        "aud": "sharbh-cli",
        "iat": now - 10,
        "nbf": now - 10,
        "exp": now + 600,
    });
    let sign_rs256 = |alg: &str, kid: &str, payload: &serde_json::Value| -> String {
        let header = serde_json::json!({ "alg": alg, "typ": "JWT", "kid": kid });
        let h = base64url_nopad(header.to_string().as_bytes());
        let p = base64url_nopad(payload.to_string().as_bytes());
        let signing_input = format!("{h}.{p}");
        let mut sig = vec![0u8; kp.public().modulus_len()];
        kp.sign(&RSA_PKCS1_SHA256, &rng, signing_input.as_bytes(), &mut sig)
            .unwrap_or_else(|e| panic!("sign rs256: {e}"));
        format!("{signing_input}.{}", base64url_nopad(&sig))
    };

    let valid_jwt = sign_rs256("RS256", "rsa-k1", &claims);
    let rec = verify_oidc_jwt_with_jwks(
        &valid_jwt,
        &jwks,
        "https://idp.example.com",
        "sharbh-cli",
        Some("did:web:idp.example.com"),
        now,
    )
    .unwrap_or_else(|e| panic!("expected valid rs256 jwt: {e}"));
    assert_eq!(rec.kind, FederationKind::DidWeb);
    assert_eq!(rec.subject, "carol-rsa");
    assert_eq!(rec.jwks_kid, "rsa-k1");

    // Reject tampered signature and truncated signature.
    let parts: Vec<&str> = valid_jwt.split('.').collect();
    let mut bad_sig = vec![0u8; kp.public().modulus_len()];
    let tampered_jwt = format!("{}.{}.{}", parts[0], parts[1], base64url_nopad(&bad_sig));
    assert!(
        verify_oidc_jwt_with_jwks(
            &tampered_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    bad_sig.pop();
    let short_sig_jwt = format!("{}.{}.{}", parts[0], parts[1], base64url_nopad(&bad_sig));
    assert!(
        verify_oidc_jwt_with_jwks(
            &short_sig_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    // Reject alg confusion: EdDSA header against RSA JWK, RS256 against OKP JWK.
    let eddsa_jwt = sign_rs256("EdDSA", "rsa-k1", &claims);
    assert!(
        verify_oidc_jwt_with_jwks(
            &eddsa_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    let okp_sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let okp_jwks = jwks_for(&okp_sk, "rsa-k1");
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &okp_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    // Reject mismatched JWK alg, non-sig use, short 1024-bit n, leading-zero n, even e, and e=1.
    let mut leading_zero_n = vec![0u8];
    leading_zero_n.extend_from_slice(&comps.n);
    let bad_jwks = [
        serde_json::json!({ "keys": [{ "kty": "RSA", "use": "sig", "alg": "RS384", "kid": "rsa-k1", "n": n_b64, "e": e_b64 }] }),
        serde_json::json!({ "keys": [{ "kty": "RSA", "use": "enc", "alg": "RS256", "kid": "rsa-k1", "n": n_b64, "e": e_b64 }] }),
        serde_json::json!({ "keys": [{ "kty": "RSA", "use": "sig", "alg": "RS256", "kid": "rsa-k1", "n": base64url_nopad(&comps.n[..128]), "e": e_b64 }] }),
        serde_json::json!({ "keys": [{ "kty": "RSA", "use": "sig", "alg": "RS256", "kid": "rsa-k1", "n": base64url_nopad(&leading_zero_n), "e": e_b64 }] }),
        serde_json::json!({ "keys": [{ "kty": "RSA", "use": "sig", "alg": "RS256", "kid": "rsa-k1", "n": n_b64, "e": base64url_nopad(&[0x01, 0x00, 0x00]) }] }),
        serde_json::json!({ "keys": [{ "kty": "RSA", "use": "sig", "alg": "RS256", "kid": "rsa-k1", "n": n_b64, "e": base64url_nopad(&[0x01]) }] }),
    ];
    for doc in bad_jwks {
        assert!(
            verify_oidc_jwt_with_jwks(
                &valid_jwt,
                &doc.to_string(),
                "https://idp.example.com",
                "sharbh-cli",
                None,
                now
            )
            .is_err(),
            "expected bad RSA JWK rejected: {doc}"
        );
    }
}

#[cfg(not(feature = "identity-sync"))]
#[test]
fn oidc_jwks_rs256_fails_closed_without_identity_sync() {
    let header = base64url_nopad(
        serde_json::json!({ "alg": "RS256", "typ": "JWT", "kid": "rsa-k1" })
            .to_string()
            .as_bytes(),
    );
    let payload = base64url_nopad(
        serde_json::json!({
            "iss": "https://idp.example.com",
            "sub": "carol-rsa",
            "aud": "sharbh-cli",
            "iat": 1_699_999_990i64,
            "exp": 1_700_000_600i64,
        })
        .to_string()
        .as_bytes(),
    );
    let sig = base64url_nopad(&[1u8; 256]);
    let jwt = format!("{header}.{payload}.{sig}");
    let jwks = serde_json::json!({
        "keys": [{
            "kty": "RSA",
            "use": "sig",
            "alg": "RS256",
            "kid": "rsa-k1",
            "n": base64url_nopad(&[0x80u8; 256]),
            "e": base64url_nopad(&[0x01, 0x00, 0x01]),
        }]
    })
    .to_string();
    assert!(matches!(
        verify_oidc_jwt_with_jwks(
            &jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            1_700_000_000,
        ),
        Err(IdentityError::Failure(
            IdentityFailureCode::FederationTokenInvalid,
            _
        ))
    ));

    let ps_header = base64url_nopad(
        serde_json::json!({ "alg": "PS256", "typ": "JWT", "kid": "rsa-k1" })
            .to_string()
            .as_bytes(),
    );
    let ps_jwt = format!("{ps_header}.{payload}.{sig}");
    let ps_jwks = serde_json::json!({
        "keys": [{
            "kty": "RSA",
            "use": "sig",
            "alg": "PS256",
            "kid": "rsa-k1",
            "n": base64url_nopad(&[0x80u8; 256]),
            "e": base64url_nopad(&[0x01, 0x00, 0x01]),
        }]
    })
    .to_string();
    assert!(matches!(
        verify_oidc_jwt_with_jwks(
            &ps_jwt,
            &ps_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            1_700_000_000,
        ),
        Err(IdentityError::Failure(
            IdentityFailureCode::FederationTokenInvalid,
            _
        ))
    ));

    let es384_header = base64url_nopad(
        serde_json::json!({ "alg": "ES384", "typ": "JWT", "kid": "ec-k1" })
            .to_string()
            .as_bytes(),
    );
    let es384_sig = base64url_nopad(&[1u8; 96]);
    let es384_jwt = format!("{es384_header}.{payload}.{es384_sig}");
    let es384_jwks = serde_json::json!({
        "keys": [{
            "kty": "EC",
            "crv": "P-384",
            "use": "sig",
            "alg": "ES384",
            "kid": "ec-k1",
            "x": base64url_nopad(&[2u8; 48]),
            "y": base64url_nopad(&[3u8; 48]),
        }]
    })
    .to_string();
    assert!(matches!(
        verify_oidc_jwt_with_jwks(
            &es384_jwt,
            &es384_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            1_700_000_000,
        ),
        Err(IdentityError::Failure(
            IdentityFailureCode::FederationTokenInvalid,
            _
        ))
    ));
}

#[cfg(feature = "identity-sync")]
#[test]
fn oidc_jwks_es384_and_ps256_verification_and_rejections() {
    use ring::rand::SystemRandom;
    use ring::rsa::{KeyPair as RsaKeyPair, PublicKeyComponents};
    use ring::signature::{
        ECDSA_P256_SHA256_FIXED_SIGNING, ECDSA_P384_SHA384_FIXED_SIGNING, EcdsaKeyPair, KeyPair,
        RSA_PKCS1_SHA256, RSA_PSS_SHA256,
    };

    let rng = SystemRandom::new();
    let now = 1_700_000_000i64;
    let claims = serde_json::json!({
        "iss": "https://idp.example.com",
        "sub": "dana-fapi",
        "aud": "sharbh-cli",
        "iat": now - 10,
        "nbf": now - 10,
        "exp": now + 600,
    });

    // ES384 (P-384) valid verification and cross-curve/tamper rejections.
    let p384_pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P384_SHA384_FIXED_SIGNING, &rng)
        .unwrap_or_else(|e| panic!("generate p384 keypair: {e}"));
    let p384_kp =
        EcdsaKeyPair::from_pkcs8(&ECDSA_P384_SHA384_FIXED_SIGNING, p384_pkcs8.as_ref(), &rng)
            .unwrap_or_else(|e| panic!("load p384 keypair: {e}"));
    let p384_pub = p384_kp.public_key().as_ref();
    assert_eq!(p384_pub.len(), 97);
    let p384_x = base64url_nopad(&p384_pub[1..49]);
    let p384_y = base64url_nopad(&p384_pub[49..97]);
    let es384_jwks = serde_json::json!({
        "keys": [{
            "kty": "EC",
            "crv": "P-384",
            "use": "sig",
            "alg": "ES384",
            "kid": "es384-k1",
            "x": p384_x,
            "y": p384_y,
        }]
    })
    .to_string();
    let sign_es384 = |alg: &str, kid: &str| -> String {
        let h = base64url_nopad(
            serde_json::json!({ "alg": alg, "typ": "JWT", "kid": kid })
                .to_string()
                .as_bytes(),
        );
        let p = base64url_nopad(claims.to_string().as_bytes());
        let si = format!("{h}.{p}");
        let sig = p384_kp
            .sign(&rng, si.as_bytes())
            .unwrap_or_else(|e| panic!("sign es384: {e}"));
        format!("{si}.{}", base64url_nopad(sig.as_ref()))
    };
    let es384_jwt = sign_es384("ES384", "es384-k1");
    let es384_rec = verify_oidc_jwt_with_jwks(
        &es384_jwt,
        &es384_jwks,
        "https://idp.example.com",
        "sharbh-cli",
        Some("did:web:idp.example.com"),
        now,
    )
    .unwrap_or_else(|e| panic!("expected valid es384 jwt: {e}"));
    assert_eq!(es384_rec.subject, "dana-fapi");
    assert_eq!(es384_rec.jwks_kid, "es384-k1");

    // Cross-curve confusion: P-256 JWK against ES384 JWT, and ES256 header against P-384 JWK.
    let p256_pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng)
        .unwrap_or_else(|e| panic!("generate p256 keypair: {e}"));
    let p256_kp =
        EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, p256_pkcs8.as_ref(), &rng)
            .unwrap_or_else(|e| panic!("load p256 keypair: {e}"));
    let p256_pub = p256_kp.public_key().as_ref();
    let p256_jwks = serde_json::json!({
        "keys": [{
            "kty": "EC",
            "crv": "P-256",
            "use": "sig",
            "alg": "ES256",
            "kid": "es384-k1",
            "x": base64url_nopad(&p256_pub[1..33]),
            "y": base64url_nopad(&p256_pub[33..65]),
        }]
    })
    .to_string();
    assert!(
        verify_oidc_jwt_with_jwks(
            &es384_jwt,
            &p256_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    let es256_on_p384 = sign_es384("ES256", "es384-k1");
    assert!(
        verify_oidc_jwt_with_jwks(
            &es256_on_p384,
            &es384_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    let parts: Vec<&str> = es384_jwt.split('.').collect();
    let zero_sig_jwt = format!("{}.{}.{}", parts[0], parts[1], base64url_nopad(&[0u8; 96]));
    assert!(
        verify_oidc_jwt_with_jwks(
            &zero_sig_jwt,
            &es384_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    let wrong_es384_alg_jwks = serde_json::json!({
        "keys": [{
            "kty": "EC",
            "crv": "P-384",
            "use": "sig",
            "alg": "ES256",
            "kid": "es384-k1",
            "x": p384_x,
            "y": p384_y,
        }]
    })
    .to_string();
    assert!(
        verify_oidc_jwt_with_jwks(
            &es384_jwt,
            &wrong_es384_alg_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    // PS256 (RSA-PSS) valid verification and cross-padding/tamper rejections.
    let der = decode_hex_bytes(TEST_RSA_2048_PKCS1_DER_HEX);
    let rsa_kp = RsaKeyPair::from_der(&der).unwrap_or_else(|e| panic!("load rsa keypair: {e}"));
    let comps = PublicKeyComponents::<Vec<u8>>::from(rsa_kp.public());
    let n_b64 = base64url_nopad(&comps.n);
    let e_b64 = base64url_nopad(&comps.e);
    let ps256_jwks = serde_json::json!({
        "keys": [{
            "kty": "RSA",
            "use": "sig",
            "alg": "PS256",
            "kid": "ps-k1",
            "n": n_b64,
            "e": e_b64,
        }]
    })
    .to_string();
    let sign_rsa = |hdr_alg: &str, enc: &'static dyn ring::signature::RsaEncoding| -> String {
        let h = base64url_nopad(
            serde_json::json!({ "alg": hdr_alg, "typ": "JWT", "kid": "ps-k1" })
                .to_string()
                .as_bytes(),
        );
        let p = base64url_nopad(claims.to_string().as_bytes());
        let si = format!("{h}.{p}");
        let mut sig = vec![0u8; rsa_kp.public().modulus_len()];
        rsa_kp
            .sign(enc, &rng, si.as_bytes(), &mut sig)
            .unwrap_or_else(|e| panic!("sign rsa: {e}"));
        format!("{si}.{}", base64url_nopad(&sig))
    };

    let ps256_jwt = sign_rsa("PS256", &RSA_PSS_SHA256);
    let ps_rec = verify_oidc_jwt_with_jwks(
        &ps256_jwt,
        &ps256_jwks,
        "https://idp.example.com",
        "sharbh-cli",
        Some("did:web:idp.example.com"),
        now,
    )
    .unwrap_or_else(|e| panic!("expected valid ps256 jwt: {e}"));
    assert_eq!(ps_rec.subject, "dana-fapi");
    assert_eq!(ps_rec.jwks_kid, "ps-k1");

    // Cross-padding confusion: PSS signature claimed as RS256 and PKCS1 signature claimed as PS256.
    let rs256_jwks_same_kid = serde_json::json!({
        "keys": [{
            "kty": "RSA",
            "use": "sig",
            "alg": "RS256",
            "kid": "ps-k1",
            "n": n_b64,
            "e": e_b64,
        }]
    })
    .to_string();
    let pss_as_rs256 = sign_rsa("RS256", &RSA_PSS_SHA256);
    assert!(
        verify_oidc_jwt_with_jwks(
            &pss_as_rs256,
            &rs256_jwks_same_kid,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    let pkcs1_as_ps256 = sign_rsa("PS256", &RSA_PKCS1_SHA256);
    assert!(
        verify_oidc_jwt_with_jwks(
            &pkcs1_as_ps256,
            &ps256_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    assert!(
        verify_oidc_jwt_with_jwks(
            &ps256_jwt,
            &rs256_jwks_same_kid,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    let ps_parts: Vec<&str> = ps256_jwt.split('.').collect();
    let tampered_ps = format!(
        "{}.{}.{}",
        ps_parts[0],
        ps_parts[1],
        base64url_nopad(&vec![0u8; rsa_kp.public().modulus_len()])
    );
    assert!(
        verify_oidc_jwt_with_jwks(
            &tampered_ps,
            &ps256_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
}

#[test]
fn oidc_batch_az_rejects_embedded_key_headers_bad_typ_private_jwk_and_bad_claims() {
    let sk = SigningKey::from_bytes(&[0x77u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let jwks = jwks_for(&sk, "k1");
    let now = 1_700_000_000i64;
    let base_claims = || {
        serde_json::json!({
            "iss": "https://idp.example.com",
            "sub": "alice",
            "aud": "sharbh-cli",
            "iat": now - 10,
            "nbf": now - 10,
            "exp": now + 600,
        })
    };
    let sign_raw_hdr = |hdr: serde_json::Value, body: serde_json::Value| -> String {
        let h = base64url_nopad(hdr.to_string().as_bytes());
        let p = base64url_nopad(body.to_string().as_bytes());
        let si = format!("{h}.{p}");
        let sig = sk.sign(si.as_bytes()).to_bytes();
        format!("{si}.{}", base64url_nopad(&sig))
    };

    for field in ["jwk", "jku", "x5u", "x5c"] {
        let mut hdr = serde_json::json!({ "alg": "EdDSA", "typ": "JWT", "kid": "k1" });
        hdr[field] = serde_json::json!("https://evil.invalid/jwks");
        let jwt = sign_raw_hdr(hdr, base_claims());
        assert!(
            verify_oidc_jwt_with_jwks(
                &jwt,
                &jwks,
                "https://idp.example.com",
                "sharbh-cli",
                None,
                now
            )
            .is_err(),
            "expected embedded header {field} rejected"
        );
    }

    let bad_typ = sign_raw_hdr(
        serde_json::json!({ "alg": "EdDSA", "typ": "evil+jwt", "kid": "k1" }),
        base_claims(),
    );
    assert!(
        verify_oidc_jwt_with_jwks(
            &bad_typ,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    let valid_jwt = sign_jwt(&sk, "EdDSA", "k1", &base_claims());
    let priv_jwks = serde_json::json!({
        "keys": [{
            "kty": "OKP",
            "crv": "Ed25519",
            "use": "sig",
            "kid": "k1",
            "x": base64url_nopad(&pk),
            "d": base64url_nopad(&[0x11u8; 32]),
        }]
    })
    .to_string();
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &priv_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    let bad_ops_jwks = serde_json::json!({
        "keys": [{
            "kty": "OKP",
            "crv": "Ed25519",
            "use": "sig",
            "key_ops": ["encrypt"],
            "kid": "k1",
            "x": base64url_nopad(&pk),
        }]
    })
    .to_string();
    assert!(
        verify_oidc_jwt_with_jwks(
            &valid_jwt,
            &bad_ops_jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    let mut bad_aud = base_claims();
    bad_aud["aud"] = serde_json::json!(["sharbh-cli", 42]);
    let bad_aud_jwt = sign_jwt(&sk, "EdDSA", "k1", &bad_aud);
    assert!(
        verify_oidc_jwt_with_jwks(
            &bad_aud_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    let mut long_ttl = base_claims();
    long_ttl["exp"] = serde_json::json!(now + 31 * 86_400);
    let long_ttl_jwt = sign_jwt(&sk, "EdDSA", "k1", &long_ttl);
    assert!(
        verify_oidc_jwt_with_jwks(
            &long_ttl_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    let mut nbf_eq_exp = base_claims();
    nbf_eq_exp["nbf"] = serde_json::json!(now + 10);
    nbf_eq_exp["exp"] = serde_json::json!(now + 10);
    let nbf_eq_exp_jwt = sign_jwt(&sk, "EdDSA", "k1", &nbf_eq_exp);
    assert!(
        verify_oidc_jwt_with_jwks(
            &nbf_eq_exp_jwt,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    #[cfg(feature = "identity-sync")]
    {
        use ring::rand::SystemRandom;
        use ring::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair};
        let rng = SystemRandom::new();
        let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng)
            .unwrap_or_else(|e| panic!("gen p256: {e}"));
        let kp = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.as_ref(), &rng)
            .unwrap_or_else(|e| panic!("from_pkcs8: {e}"));
        let pub_bytes = kp.public_key().as_ref();
        let p256_p: [u8; 32] = [
            0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xff,
        ];
        let oob_jwks = serde_json::json!({
            "keys": [{
                "kty": "EC",
                "crv": "P-256",
                "use": "sig",
                "kid": "es-k1",
                "x": base64url_nopad(&p256_p),
                "y": base64url_nopad(&pub_bytes[33..65]),
            }]
        })
        .to_string();
        let h = base64url_nopad(
            serde_json::json!({ "alg": "ES256", "typ": "JWT", "kid": "es-k1" })
                .to_string()
                .as_bytes(),
        );
        let p = base64url_nopad(base_claims().to_string().as_bytes());
        let si = format!("{h}.{p}");
        let sig = kp
            .sign(&rng, si.as_bytes())
            .unwrap_or_else(|e| panic!("sign es256: {e}"));
        let es_jwt = format!("{si}.{}", base64url_nopad(sig.as_ref()));
        assert!(
            verify_oidc_jwt_with_jwks(
                &es_jwt,
                &oob_jwks,
                "https://idp.example.com",
                "sharbh-cli",
                None,
                now
            )
            .is_err()
        );

        use ring::signature::ECDSA_P384_SHA384_FIXED_SIGNING;
        let pkcs8_384 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P384_SHA384_FIXED_SIGNING, &rng)
            .unwrap_or_else(|e| panic!("gen p384: {e}"));
        let kp_384 =
            EcdsaKeyPair::from_pkcs8(&ECDSA_P384_SHA384_FIXED_SIGNING, pkcs8_384.as_ref(), &rng)
                .unwrap_or_else(|e| panic!("from_pkcs8 p384: {e}"));
        let pub_384 = kp_384.public_key().as_ref();
        let p384_p: [u8; 48] = [
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xfe, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0xff, 0xff, 0xff, 0xff,
        ];
        let oob_p384_jwks = serde_json::json!({
            "keys": [{
                "kty": "EC",
                "crv": "P-384",
                "use": "sig",
                "kid": "es384-k1",
                "x": base64url_nopad(&p384_p),
                "y": base64url_nopad(&pub_384[49..97]),
            }]
        })
        .to_string();
        let h384 = base64url_nopad(
            serde_json::json!({ "alg": "ES384", "typ": "JWT", "kid": "es384-k1" })
                .to_string()
                .as_bytes(),
        );
        let si384 = format!("{h384}.{p}");
        let sig384 = kp_384
            .sign(&rng, si384.as_bytes())
            .unwrap_or_else(|e| panic!("sign es384: {e}"));
        let es384_jwt = format!("{si384}.{}", base64url_nopad(sig384.as_ref()));
        assert!(
            verify_oidc_jwt_with_jwks(
                &es384_jwt,
                &oob_p384_jwks,
                "https://idp.example.com",
                "sharbh-cli",
                None,
                now
            )
            .is_err()
        );

        let e_b64 = base64url_nopad(&[0x01, 0x00, 0x01]);
        let mut even_n = vec![0x80u8; 256];
        even_n[255] = 0xfe;
        let mut short_bits_n = vec![0x01u8; 256];
        short_bits_n[255] = 0xff;
        let mut valid_shape_n = vec![0x80u8; 256];
        valid_shape_n[255] = 0xff;
        let zero_sig = vec![0u8; 256];
        let nonzero_sig = vec![0x01u8; 256];
        for (alg, n, sig) in [
            ("RS256", &even_n, &nonzero_sig),
            ("RS256", &short_bits_n, &nonzero_sig),
            ("RS256", &valid_shape_n, &zero_sig),
            ("PS256", &even_n, &nonzero_sig),
            ("PS256", &short_bits_n, &nonzero_sig),
            ("PS256", &valid_shape_n, &zero_sig),
        ] {
            let rsa_jwks = serde_json::json!({
                "keys": [{
                    "kty": "RSA",
                    "use": "sig",
                    "kid": "rsa-bad",
                    "n": base64url_nopad(n),
                    "e": &e_b64,
                }]
            })
            .to_string();
            let hr = base64url_nopad(
                serde_json::json!({ "alg": alg, "typ": "JWT", "kid": "rsa-bad" })
                    .to_string()
                    .as_bytes(),
            );
            let rsa_jwt = format!("{hr}.{p}.{}", base64url_nopad(sig));
            let err = verify_oidc_jwt_with_jwks(
                &rsa_jwt,
                &rsa_jwks,
                "https://idp.example.com",
                "sharbh-cli",
                None,
                now,
            );
            assert!(err.is_err(), "expected {alg} rejection");
        }
    }
}

#[test]
fn oidc_did_web_and_rfc8628_reject_recovery_kit_material() {
    for bad_did in [
        "did:web:srx-rk1-secret.example",
        "did:web:example.com:SRX-RK1-leak",
        "did:web:example.com:srx-pqc-sk1:deadbeef",
        "did:web:example.com:S\u{200B}RX-RK1-obfus",
    ] {
        assert!(matches!(
            parse_and_validate_did_web(bad_did),
            Err(IdentityError::Failure(
                IdentityFailureCode::FederationTokenInvalid,
                _
            ))
        ));
    }

    let ok_start = OidcDeviceAuthStart {
        device_code: "dev-123".to_owned(),
        user_code: "ABCD-EFGH".to_owned(),
        verification_uri: "https://idp.example.com/device".to_owned(),
        expires_in_secs: 600,
        interval_secs: 5,
    };
    let mut bad_uri = ok_start.clone();
    bad_uri.verification_uri = "https://idp.example.com/sRx-Rk1-leak".to_owned();
    assert!(validate_rfc8628_device_auth(&bad_uri).is_err());

    let mut bad_dev = ok_start.clone();
    bad_dev.device_code = "prefix-SRX-RK1-secret".to_owned();
    assert!(validate_rfc8628_device_auth(&bad_dev).is_err());

    let mut bad_user = ok_start;
    bad_user.user_code = "srx-rk1-code".to_owned();
    assert!(validate_rfc8628_device_auth(&bad_user).is_err());

    let sk = SigningKey::from_bytes(&[0x77u8; 32]);
    let now = 1_700_000_000i64;
    let claims = serde_json::json!({
        "iss": "https://idp.example.com",
        "sub": "alice",
        "aud": "sharbh-cli",
        "iat": now - 10,
        "exp": now + 300,
    });
    let jwt = sign_jwt(&sk, "EdDSA", "kid-ok", &claims);
    let jwks = jwks_for(&sk, "kid-ok");

    assert!(
        verify_oidc_jwt_with_jwks(
            &jwt,
            &jwks,
            "https://SRX-RK1-SECRET.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );
    assert!(
        verify_oidc_jwt_with_jwks(
            &jwt,
            &jwks,
            "https://idp.example.com",
            "aud-srx-rk1-leak",
            None,
            now
        )
        .is_err()
    );

    let rk_kid = "kid-sRx-Rk1-leak";
    let jwt_rk_kid = sign_jwt(&sk, "EdDSA", rk_kid, &claims);
    let jwks_rk_kid = jwks_for(&sk, rk_kid);
    assert!(
        verify_oidc_jwt_with_jwks(
            &jwt_rk_kid,
            &jwks_rk_kid,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    let claims_rk_sub = serde_json::json!({
        "iss": "https://idp.example.com",
        "sub": "alice-srx-rk1-leak",
        "aud": "sharbh-cli",
        "iat": now - 10,
        "exp": now + 300,
    });
    let jwt_rk_sub = sign_jwt(&sk, "EdDSA", "kid-ok", &claims_rk_sub);
    assert!(
        verify_oidc_jwt_with_jwks(
            &jwt_rk_sub,
            &jwks,
            "https://idp.example.com",
            "sharbh-cli",
            None,
            now
        )
        .is_err()
    );

    let long_kid = "k".repeat(200);
    let jwt_long_kid = sign_jwt(&sk, "EdDSA", &long_kid, &claims);
    let jwks_long_kid = jwks_for(&sk, &long_kid);
    let rec = verify_oidc_jwt_with_jwks(
        &jwt_long_kid,
        &jwks_long_kid,
        "https://idp.example.com",
        "sharbh-cli",
        None,
        now,
    );
    assert!(rec.is_ok());
}
