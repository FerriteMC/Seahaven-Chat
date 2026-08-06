# Seahaven Chat

Official compiled Rust plugin for [Seahaven](../Seahaven).

## Development

Keep this repository beside the Seahaven repository so the local `seahaven-api` dependency resolves:

```text
parent/
├── Seahaven/
└── Seahaven-Chat/
```

Build and test with:

```sh
cargo check
cargo test
```

The plugin is statically linked into Seahaven when its Cargo feature is enabled.

## License

MIT
