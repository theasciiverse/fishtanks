# Fishtanks (Asciiverse packaging)

Daniel Retamal's aquarium with a game under it (Rust, Ratatui, MIT), packaged
for the Asciiverse catalog (id `fishtanks`, kind `game`, genre `simulation`).
Not our code: keep our changes small and separate, and list every one in
PATCHES.md. Follow upstream's habits in `CONTRIBUTING.md` (no code comments,
every view works at 40x14).

- `upstream` is github.com/daniel-retamal/fishtanks (branch `main`, tags `v*`,
  which we never push); ours is branch `asciiverse`, `origin`
  github.com/theasciiverse/fishtanks.
- Build: `cargo build --release --locked`; test: `cargo test --locked
  --no-fail-fast` (2,200 tests, about two minutes), `cargo clippy --all-targets
  -- -D warnings`, `cargo fmt --check`.
- After a merge: read all new texts for the family rule, look for new network
  use, and if an enemy we renamed changed, keep `RENAMED` in
  `src/dungeon/bestiary/mod.rs` right.
- `fishtanks --debug` opens a separate save where `/spawn koi`, `/add cash
  5000` and `/give` work. `cargo run --example fishplay -- scene.play --print`
  runs a scripted scene.
- State is in `$XDG_STATE_HOME/fishtanks`. Scripted runs set a scratch `HOME`,
  `XDG_STATE_HOME` and `XDG_DATA_HOME` (old saves are copied from there) in the
  same command.
- Release: tag `v<version>-av.<n>`, push it, then run `asciiverse-smoke`.
- Preview: `asciiverse/record-preview.sh target/release/fishtanks`.
- Catalog drafts: `asciiverse/fishtanks.toml` and `.md`, copied to hub.
