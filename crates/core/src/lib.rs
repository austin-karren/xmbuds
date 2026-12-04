//! Device state and policy as pure machines: facts and the clock in, actions out.
//!
//! Shaped after `crates/core` in superultrainc/pods. No sockets, no D-Bus, no
//! `PipeWire` here, so every behaviour is testable against `xmbuds-fake`.
