#![forbid(unsafe_code)]

use srx_sandbox::{IpCidr, SsrfPolicy, check_ip_with_policy, parse_and_check_host_with_policy};
use std::net::IpAddr;

fn ip(s: &str) -> IpAddr {
    s.parse().unwrap_or_else(|e| panic!("parse ip {s}: {e}"))
}

#[test]
fn ip_cidr_parse_and_match_bounds() {
    let v4 = IpCidr::parse("198.51.200.0/24").unwrap_or_else(|e| panic!("cidr v4: {e}"));
    assert!(v4.contains(ip("198.51.200.1")));
    assert!(!v4.contains(ip("198.51.201.1")));
    assert!(!v4.contains(ip("2001:db9::1")));

    let v4_zero = IpCidr::parse("0.0.0.0/0").unwrap_or_else(|e| panic!("cidr v4/0: {e}"));
    assert!(v4_zero.contains(ip("1.2.3.4")));

    let v6 = IpCidr::parse("2001:db9::/32").unwrap_or_else(|e| panic!("cidr v6: {e}"));
    assert!(v6.contains(ip("2001:db9::42")));
    assert!(!v6.contains(ip("2001:dba::1")));

    let v6_zero = IpCidr::parse("::/0").unwrap_or_else(|e| panic!("cidr v6/0: {e}"));
    assert!(v6_zero.contains(ip("fd00::1")));

    for bad in ["", "10.0.0.0", "10.0.0.0/33", "fd00::/129", "10.0.0.0/8\n"] {
        assert!(IpCidr::parse(bad).is_err(), "expected error for {bad:?}");
    }
}

#[test]
fn ssrf_policy_airgap_lan_vpn_mesh_and_internet_relay() {
    let airgap = SsrfPolicy::AirgapLocal;
    for addr in ["10.0.0.1", "100.64.1.2", "fd12::1", "1.1.1.1", "127.0.0.1"] {
        assert!(check_ip_with_policy(ip(addr), &airgap).is_err());
    }

    let lan = SsrfPolicy::LanVpnMesh {
        vpn_cidrs: vec![
            IpCidr::parse("198.51.200.0/24").unwrap_or_else(|e| panic!("v4 cidr: {e}")),
            IpCidr::parse("2001:db9::/32").unwrap_or_else(|e| panic!("v6 cidr: {e}")),
        ],
    };
    for allowed in [
        "10.0.0.5",
        "192.168.1.20",
        "100.64.1.2",
        "100.127.255.254",
        "fd12:3456::1",
        "::ffff:100.64.1.2",
        "198.51.200.42",
        "2001:db9::7",
    ] {
        assert!(
            check_ip_with_policy(ip(allowed), &lan).is_ok(),
            "expected {allowed} allowed under LanVpnMesh"
        );
    }
    for denied in [
        "127.0.0.1",
        "::1",
        "::ffff:127.0.0.1",
        "169.254.169.254",
        "::ffff:169.254.169.254",
        "fe80::1",
        "224.0.0.1",
        "1.1.1.1",
        "2606:4700::1",
    ] {
        assert!(
            check_ip_with_policy(ip(denied), &lan).is_err(),
            "expected {denied} denied under LanVpnMesh"
        );
    }

    let inet = SsrfPolicy::InternetRelay;
    assert!(check_ip_with_policy(ip("1.1.1.1"), &inet).is_ok());
    for denied in [
        "10.0.0.5",
        "100.64.1.2",
        "fd12::1",
        "127.0.0.1",
        "169.254.169.254",
        "224.0.0.1",
    ] {
        assert!(check_ip_with_policy(ip(denied), &inet).is_err());
    }

    assert!(parse_and_check_host_with_policy("localhost", &lan).is_err());
    assert!(parse_and_check_host_with_policy("100.64.2.3", &lan).is_ok());
    assert!(parse_and_check_host_with_policy("1.1.1.1", &lan).is_err());
}

#[test]
fn lan_vpn_mesh_blocks_all_reserved_ranges_even_under_broad_vpn_cidrs() {
    let broad = SsrfPolicy::LanVpnMesh {
        vpn_cidrs: vec![
            IpCidr::parse("0.0.0.0/0").unwrap_or_else(|e| panic!("v4/0 cidr: {e}")),
            IpCidr::parse("::/0").unwrap_or_else(|e| panic!("v6/0 cidr: {e}")),
        ],
    };

    for (addr, reason) in [
        ("0.0.0.0", "ipv4_unspecified_0_8"),
        ("0.1.2.3", "ipv4_unspecified_0_8"),
        ("127.0.0.1", "ipv4_loopback"),
        ("169.254.169.254", "ipv4_link_local_metadata"),
        ("192.0.0.1", "ipv4_ietf_protocol_192_0_0_24"),
        ("192.0.2.1", "ipv4_testnet_192_0_2_24"),
        ("198.18.0.1", "ipv4_benchmark_198_18_15"),
        ("198.19.255.254", "ipv4_benchmark_198_18_15"),
        ("198.51.100.1", "ipv4_testnet_198_51_100_24"),
        ("203.0.113.1", "ipv4_testnet_203_0_113_24"),
        ("224.0.0.1", "ipv4_multicast"),
        ("240.0.0.0", "ipv4_reserved_or_broadcast"),
        ("255.255.255.255", "ipv4_reserved_or_broadcast"),
        ("::", "ipv6_unspecified"),
        ("::1", "ipv6_loopback"),
        ("::1.2.3.4", "ipv6_ipv4_compatible"),
        ("::ffff:0:1.2.3.4", "ipv6_ipv4_translated"),
        ("100::1", "ipv6_discard_100_64"),
        ("fe80::1", "ipv6_link_local"),
        ("febf::1", "ipv6_link_local"),
        ("ff02::1", "ipv6_multicast"),
        ("64:ff9b::1.2.3.4", "ipv6_nat64"),
        ("2001:2::1", "ipv6_benchmark_2001_2_48"),
        ("2001:db8::1", "ipv6_documentation_2001_db8_32"),
        ("2002:c000:0201::1", "ipv6_6to4"),
        ("2001::1", "ipv6_teredo"),
        ("::ffff:192.0.2.1", "ipv4_testnet_192_0_2_24"),
    ] {
        let err = check_ip_with_policy(ip(addr), &broad)
            .err()
            .unwrap_or_else(|| panic!("expected {addr} blocked with {reason}"));
        assert!(
            err.to_string().contains(reason),
            "expected {addr} error {err:?} to contain {reason:?}"
        );
    }

    for allowed in [
        "1.1.1.1",
        "192.0.1.1",
        "192.0.3.1",
        "192.1.0.1",
        "198.17.255.1",
        "198.20.0.1",
        "198.50.100.1",
        "198.51.99.1",
        "198.51.101.1",
        "203.0.112.1",
        "203.0.114.1",
        "203.1.113.1",
        "223.255.255.1",
        "2606:4700::1",
        "100:1::1",
        "100:0:1::1",
        "100:0:0:1::1",
        "64:ff9c::1",
        "65:ff9b::1",
        "2001:2:1::1",
        "2001:3::1",
        "2001:db9::1",
        "2003::1",
        "2001:1::1",
        "0:0:0:0:ffff:1:102:304",
        "0:0:0:0:0:1:102:304",
        "fe00::1",
        "fec0::1",
    ] {
        assert!(
            check_ip_with_policy(ip(allowed), &broad).is_ok(),
            "expected {allowed} allowed under broad vpn_cidrs"
        );
    }

    let empty = SsrfPolicy::LanVpnMesh { vpn_cidrs: vec![] };
    for allowed in ["100.64.0.0", "100.127.255.255", "fc00::1", "fdff:ffff::1"] {
        assert!(
            check_ip_with_policy(ip(allowed), &empty).is_ok(),
            "expected {allowed} allowed under empty vpn_cidrs"
        );
    }
    for denied in ["100.63.255.255", "100.128.0.0", "fbff::1", "fe00::1"] {
        assert!(
            check_ip_with_policy(ip(denied), &empty).is_err(),
            "expected {denied} denied under empty vpn_cidrs"
        );
    }
}
