# barrow_data

Reads and checks the barrow content under `data/stamps`, `data/districts` and `data/fields`. It is a crate of its own, outside the game's workspace, so the game builds without it. `src/schema.rs` holds the serde types the files parse into; the field generator can take them over as they are.

```sh
cargo run --manifest-path tools/barrow_data/Cargo.toml -- check      # every rule; exits 1 on a problem
cargo run --manifest-path tools/barrow_data/Cargo.toml -- summary    # counts, sizes and how full each district is
cargo run --manifest-path tools/barrow_data/Cargo.toml -- show <id>  # one stamp, drawn
cargo run --manifest-path tools/barrow_data/Cargo.toml -- legend     # the glyph table
cargo test --manifest-path tools/barrow_data/Cargo.toml              # the same rules, as tests
```

The rules are described where the data is: `data/stamps/README.md`, `data/districts/README.md` and `data/fields/README.md`.
