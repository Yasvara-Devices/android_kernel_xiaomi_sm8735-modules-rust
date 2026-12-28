# android_kernel_xiaomi_sm8735-modules-rust

107 pure-Rust (`#![no_std]`) external kernel modules for Xiaomi POCO F7 (`onyx` / SM8735) targeting ACK Linux 7.4 (`Yasvara-Devices/android_kernel_xiaomi_sm8735`, branch `7.4`).

- **Baseline**: generated via `kawal forge build-ko --all` from `Yasvara-Devices/android_kernel_xiaomi_sm8735-modules` (`7.4`, `c5b31a36be`).
- **Goal**: decouple from C sources and iteratively optimize hotpaths and idiomatic Rust safety/performance with full git history.
- **Audit summary**: see `audit.md`.
