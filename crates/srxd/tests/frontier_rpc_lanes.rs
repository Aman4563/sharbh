//! `Tier 1` tests for `ADR-0038` `CapFlags 1 << 41..=44` and `FRONTIER_RANGE` RPC lanes.

use srx_proto::rpc_kind::{
    CMD_CACHE_EXPLAIN, CMD_CACHE_LEASE_PIN, CMD_CONTEXT_IR_EXPORT, CMD_OUTBOX_DISCARD,
    CMD_OUTBOX_LIST, CMD_OUTBOX_PROMOTE, CMD_REPLAY_BRANCH_FORK, CMD_REPLAY_TAPE_INSPECT,
    CMD_RULE_INSPECT, CMD_RULE_LIST, CMD_RULE_PROMOTE, CMD_RULE_QUARANTINE,
};
use srx_proto::{CapFlags, ClientHello, HandshakeAuth, SocketPlane};
use srxd::rpc_lanes::{Lane, RpcLanes};
use srxd::{DAEMON_PROTO_VERSION, DaemonRuntime};

#[test]
fn daemon_advertises_and_negotiates_all_four_adr0038_caps() {
    let required = CapFlags::REPLAY_TAPE_V2
        | CapFlags::SHADOW_OUTBOX_V1
        | CapFlags::CONTEXT_IR_V1
        | CapFlags::LOCAL_RULES_V1;
    assert_eq!(required.bits(), 0b1111u64 << 41);
    assert!(DaemonRuntime::DAEMON_SUPPORTED_CAPS.contains(required));

    let hello = ClientHello {
        plane: SocketPlane::Client,
        min_ver: DAEMON_PROTO_VERSION,
        max_ver: DAEMON_PROTO_VERSION,
        client_caps: required.bits(),
        client_nonce: [0x11; 32],
        auth: HandshakeAuth::OsPeerCredOnly,
    };
    let (server_hello, _ready) =
        DaemonRuntime::handshake(&hello).unwrap_or_else(|e| panic!("handshake: {e}"));
    assert_eq!(server_hello.session_caps & required.bits(), required.bits());
}

#[test]
fn frontier_range_opcodes_map_strictly_to_adr0038_lanes_and_concurrency() {
    let expected = [
        (CMD_REPLAY_BRANCH_FORK, Lane::Serial),
        (CMD_REPLAY_TAPE_INSPECT, Lane::Control),
        (CMD_OUTBOX_LIST, Lane::Control),
        (CMD_OUTBOX_PROMOTE, Lane::Serial),
        (CMD_OUTBOX_DISCARD, Lane::Serial),
        (CMD_CONTEXT_IR_EXPORT, Lane::Control),
        (CMD_CACHE_EXPLAIN, Lane::Control),
        (CMD_CACHE_LEASE_PIN, Lane::Relay),
        (CMD_RULE_LIST, Lane::Control),
        (CMD_RULE_INSPECT, Lane::Control),
        (CMD_RULE_PROMOTE, Lane::Serial),
        (CMD_RULE_QUARANTINE, Lane::Serial),
    ];
    for (opcode, lane) in expected {
        assert_eq!(Lane::for_kind(opcode), lane, "opcode {opcode:#06x}");
    }

    let lanes = RpcLanes::new();
    // Control lane permits concurrent acquisition.
    let c1 = lanes.semaphore(Lane::Control).try_acquire();
    let c2 = lanes.semaphore(Lane::Control).try_acquire();
    assert!(c1.is_ok() && c2.is_ok());

    // Serial and Relay lanes strictly serialize to 1 permit.
    let s1 = lanes.semaphore(Lane::Serial).try_acquire();
    let s2 = lanes.semaphore(Lane::Serial).try_acquire();
    assert!(s1.is_ok() && s2.is_err());

    let r1 = lanes.semaphore(Lane::Relay).try_acquire();
    let r2 = lanes.semaphore(Lane::Relay).try_acquire();
    assert!(r1.is_ok() && r2.is_err());
}
