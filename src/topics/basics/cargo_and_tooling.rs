//! @title Cargo, Crates, Profiles & Compilation Pipeline
//! @chapter Ch. 1 (Getting Started) & Ch. 14.1 (Profiles)
//! @editions 2018, 2021, 2024
//! @summary Understand how rustc, Cargo.toml, Cargo.lock, compilation profiles, and conditional attributes turn Rust source into native binaries.
//! @order 1

use crate::outln;

/// Models a Cargo build profile configuration and compares debug vs release behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildProfile {
    pub name: &'static str,
    pub opt_level: u8,
    pub overflow_checks: bool,
    pub debug_assertions: bool,
    pub lto: bool,
}

pub const DEV_PROFILE: BuildProfile = BuildProfile {
    name: "dev (cargo build / cargo run)",
    opt_level: 0,
    overflow_checks: true,
    debug_assertions: true,
    lto: false,
};

pub const RELEASE_PROFILE: BuildProfile = BuildProfile {
    name: "release (cargo build --release)",
    opt_level: 3,
    overflow_checks: false,
    debug_assertions: false,
    lto: false,
};

/// Demonstrates compile-time configuration detection via `cfg!` and integer wrapping vs checked ops.
pub fn current_build_diagnostics() -> (&'static str, bool, bool) {
    let profile = if cfg!(debug_assertions) { "debug" } else { "release" };
    let target_os = if cfg!(target_os = "windows") {
        true
    } else {
        cfg!(unix)
    };
    (profile, target_os, usize::BITS == 64)
}

/// Evaluates `u8` wrapping vs checked vs saturating arithmetic regardless of build profile.
pub fn arithmetic_modes(a: u8, b: u8) -> (Option<u8>, u8, u8) {
    (a.checked_add(b), a.wrapping_add(b), a.saturating_add(b))
}

pub fn demo() -> String {
    let mut buf = String::new();
    let (prof, os_known, is_64) = current_build_diagnostics();
    outln!(buf, "Active build mode: {prof} (known_os={os_known}, 64bit={is_64})");
    outln!(buf, "DEV_PROFILE     => opt={}, overflow_checks={}", DEV_PROFILE.opt_level, DEV_PROFILE.overflow_checks);
    outln!(buf, "RELEASE_PROFILE => opt={}, overflow_checks={}", RELEASE_PROFILE.opt_level, RELEASE_PROFILE.overflow_checks);

    let (chk, wrap, sat) = arithmetic_modes(250, 10);
    outln!(buf, "250_u8 + 10_u8 => checked={chk:?}, wrapping={wrap}, saturating={sat}");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_defaults_match_cargo_spec() {
        assert_eq!(DEV_PROFILE.opt_level, 0);
        assert!(DEV_PROFILE.overflow_checks);
        assert_eq!(RELEASE_PROFILE.opt_level, 3);
        assert!(!RELEASE_PROFILE.overflow_checks);
    }

    #[test]
    fn explicit_overflow_modes_are_profile_independent() {
        assert_eq!(arithmetic_modes(250, 10), (None, 4, 255));
        assert_eq!(arithmetic_modes(100, 20), (Some(120), 120, 120));
    }
}
