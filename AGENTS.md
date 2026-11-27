# AGENTS — SigmaOS-sys-declare

- Preserve `#![forbid(unsafe_code)]`.
- Keep `diff()` pure (no side-effects) — agents must not add I/O to it.
- 6+ AAA tests minimum.
- No references to nixos, nix-env, or any foreign distro in public APIs.
