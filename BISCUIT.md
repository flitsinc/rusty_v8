# Biscuit's fork of rusty_v8

This branch builds the `v8` crate's V8 library from a newer V8 patch release than upstream has rolled, for Biscuit's isolate runner (ISS-4124).

- The Rust code is unchanged from the upstream tag the branch starts from (`v158.0.0`). Only the `v8` submodule moves.
- `v8` points to `flitsinc/v8` branch `biscuit/15.8.62.105`: upstream V8 tag `15.8.62.105` (`ddbfe3489a2a`) plus Deno's four patches from `denoland/v8` `15.8-lkgr-denoland` (`d0b1ee82b187`). Public V8 headers between 15.8.62.23 and 15.8.62.105 differ only in comments and `v8-version.h`, so the generated bindings are unchanged.
- `tests/test_api.rs` `wasm_streaming_callback` pumps the message loop after `finish()`: since V8 15.8.62.84 ("[wasm][streaming] Always defer WasmStreaming::Finish") stream completion runs in a foreground task.
- `.github/workflows/biscuit-release.yml` builds the release library for `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin`, runs the crate's tests, attests build provenance and publishes the files with `SHA256SUMS` on tags named `v<crate version>-biscuit.<n>`.
- Consumers keep the crate version from crates.io and set `RUSTY_V8_MIRROR=https://github.com/flitsinc/rusty_v8/releases/download` and `RUSTY_V8_MIRROR_TAG=<tag>`, and pin each file's SHA-256.

Biscuit's nightly security review checks that this fork follows V8's 15.8 branch and upstream rusty_v8, and that it still builds and passes in Biscuit's isolate runner.
