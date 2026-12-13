# 04: Split the store

**What to build:** File system access (the `FileSystem` port, the real and the in-memory implementations) and the file format (serde models, YAML output, mapping to the domain) each get their own module. Load, save, the schema version check and the error types stay in the store module.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] File system access lives in its own module
- [x] The file format lives in its own module
- [x] The saved file format is byte-for-byte unchanged (store tests prove it)
- [x] Every resulting store file is at or below 300 lines
- [x] No behavior change; existing test assertions unchanged (only `use` paths may change)
- [x] `cargo test` and `cargo clippy --all-targets -- -D warnings` pass
