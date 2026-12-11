---
"pnpm": minor
---

`pnpm login --cargo-registry <name>` now also writes the granted token to Cargo's `credentials.toml` (`[registry]` for `crates-io`, `[registries.<name>]` otherwise), so the same token serves `cargo login --registry <name>` against registries that share pnpm's tokens, such as a pnpr `protocol: cargo` registry.
