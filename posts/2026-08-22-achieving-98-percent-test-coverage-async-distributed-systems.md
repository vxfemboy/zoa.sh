---
title: Achieving 98% Test Coverage in Async Distributed Systems
short_title: 98% Coverage in Async Rust
subtitle: Property-Based Testing and Mock Isolation for Complex Backends
date: 2026-08-22
slug: achieving-98-percent-test-coverage-async-distributed-systems
tags: testing, qa, rust, python, devops
---

# Achieving 98% Test Coverage in Async Distributed Systems

## Table of Contents
1. [The Context / The Problem](#the-context-the-problem)
2. [The Deep-Dive / Root Cause Analysis](#the-deep-dive-root-cause-analysis)
3. [The Implementation / Architecture](#the-implementation-architecture)
4. [Lessons Learned & Best Practices](#lessons-learned-best-practices)
5. [References](#references)

---

## The Context / The Problem

Testing asynchronous distributed systems is notoriously deceptive: unit tests report 100% green builds, yet production systems crumble under unexpected network timeouts, out-of-order packet interleavings, and half-open socket states. In our multi-POP infrastructure controller, code coverage hovered around 65%, with critical error-handling paths and retry fallbacks completely unexercised.

The challenge stemmed from tightly coupled network boundaries. Functions responsible for BGP route orchestration, DNS zone replication, and database failover directly invoked socket I/O, `systemd` controllers, and remote RPC endpoints. Writing tests required standing up full virtual machines, making test runs painfully slow (over 12 minutes per suite) and notoriously flaky under CI load.

To eliminate production regressions and build confidence for automated continuous deployments, we set an audacious engineering goal: achieve 98% branch test coverage across our core async Rust and Python control planes while keeping full CI test runs under 45 seconds.

---

## The Deep-Dive / Root Cause Analysis

Auditing our untested code paths revealed three primary structural barriers to high test coverage in systems software:

### 1. Hardcoded I/O Side Effects

Functions mixed protocol decision logic directly with network syscalls. For example, a BGP health checker would determine route withdrawal and immediately call `std::process::Command::new("birdc")`. Testing edge failure scenarios required mocking external operating system state or injecting fake binaries into `$PATH`.

### 2. Async Non-Determinism & Race Invisibility

Standard unit tests cannot easily explore thread interleaving orders. A race condition between an incoming HTTP request and a background cache eviction might occur once every 10,000 requests, eluding traditional assertion suites while wreaking havoc in production.

---

## The Implementation / Architecture

We re-architected the system around pure trait-based dependency injection, fast in-memory mock runtimes with `tokio::test`, and property-based generative testing using `proptest`.

### 1. Hexagonal Trait Isolation for System Subsystems

Every operating system dependency (routing daemons, DNS servers, file I/O) is abstracted behind zero-cost traits:

```rust
use async_trait::async_trait;
use std::net::IpAddr;

#[async_trait]
pub trait RoutingEngine: Send + Sync {
    async fn announce_prefix(&self, prefix: &str, next_hop: IpAddr) -> Result<(), SystemError>;
    async fn withdraw_prefix(&self, prefix: &str) -> Result<(), SystemError>;
    async fn is_peer_established(&self, peer_ip: IpAddr) -> Result<bool, SystemError>;
}

// Production implementation
pub struct BirdRoutingEngine;

#[async_trait]
impl RoutingEngine for BirdRoutingEngine {
    async fn announce_prefix(&self, prefix: &str, _next_hop: IpAddr) -> Result<(), SystemError> {
        tokio::process::Command::new("birdc")
            .arg("enable")
            .arg(prefix)
            .status()
            .await
            .map_err(|e| SystemError::Io(e.to_string()))?;
        Ok(())
    }
    // ...
}

// Test Mock implementation with atomic state recording
pub struct MockRoutingEngine {
    pub announced: std::sync::Arc<parking_lot::Mutex<Vec<String>>>,
    pub peer_alive: std::sync::atomic::AtomicBool,
}
```

### 2. Property-Based State Machine Testing

We used `proptest` to throw randomized event streams at our failover state machine, verifying that invariant properties hold across millions of state transitions:

```rust
use proptest::prelude::*;

#[derive(Debug, Clone)]
enum ClusterEvent {
    NodeHeartbeat(u64),
    NodeTimeout(u64),
    NetworkPartition,
    PartitionHealed,
}

proptest! {
    #[test]
    fn test_split_brain_impossible(events in prop::collection::vec(any::<ClusterEvent>(), 1..100)) {
        let mut cluster = ClusterStateMachine::new();
        for event in events {
            cluster.apply_event(event);
            // Invariant: At no point can two primary leaders coexist
            let primaries = cluster.get_active_primaries();
            prop_assert!(primaries.len() <= 1, "Split-brain detected: multiple active primaries!");
        }
    }
}
```

### 3. Tarpaulin Coverage Pipeline

We integrated `cargo-tarpaulin` into our pre-commit git hooks and CI pipeline, failing any build that introduces uncovered branches in core modules:

```bash
cargo tarpaulin --out Xml --output-dir target/coverage \
  --exclude-files "tests/*" "src/bin/*" \
  --fail-under 98
```

---

## Lessons Learned & Best Practices

1. **Decouple Policy from Mechanism**: Isolating protocol logic from syscalls turned flaky 10-second end-to-end integration tests into 2-millisecond deterministic unit tests.
2. **Property Tests Find Edge Cases Humans Miss**: Generative testing uncovered a subtle three-node partition bug where a flapping heartbeat caused an infinite loop in leader election—a bug that had survived three manual code reviews.
3. **High Coverage Accelerates Feature Velocity**: With 98% branch coverage, refactoring core async routing loops went from a terrifying multi-day manual testing ordeal to a confident 15-minute code change.

---

## References

- [Proptest: Hypothesis-like Property Testing for Rust](https://docs.rs/proptest/)
- [Cargo Tarpaulin: Code Coverage Tool for Rust](https://github.com/xd009642/tarpaulin)
- [Hexagonal Architecture (Ports and Adapters)](https://alistair.cockburn.us/hexagonal-architecture/)
