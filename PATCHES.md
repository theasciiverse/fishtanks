# Changes from upstream

This is the Asciiverse packaging of
[Fishtanks](https://github.com/daniel-retamal/fishtanks) by Daniel Retamal, an
aquarium and a game in Rust (MIT, `LICENSE`). Upstream is the `upstream`
remote; this build is `main` at cf21f28 (October 23, 2026), which is v1.6.2.
The `asciiverse` branch carries the changes below, in small commits, so that
updates merge easily. Prices, odds, fights and fishes are upstream's.

## Code

- **No update check** (`src/update.rs`, `src/app/news.rs` and `tests/update.rs`
  removed; `src/main.rs`, `src/cli.rs`, `src/app/`, `Cargo.toml`): upstream asks
  GitHub for a newer version and can replace its own program. `av` does that
  here. It was the only thing that used the network.
- **Plainer words** (`src/dungeon/`, `src/fishes/`,
  `src/consumable.rs`, tests): children play this too, the Cashfish quoted a
  song, and the milk's four effects had the names of another game's skills.

  | Where | Upstream | Here |
  | --- | --- | --- |
  | A Holyfish's sin | Lust | Longing |
  | The Cashfish's quote | Gonna be, gonna be golden | Every scale a coin, glub |
  | Floor 6, an enemy and its trait | Tumor Puffer, Cysts | Lumpy Puffer, Blisters |
  | Floor 10, an enemy | Unborn, "Something curled in a caul, not finished." | Unhatched, "Something curled in an egg, not finished." |
  | Floor 10, an enemy | Umbilicus, "its cord comes out of the dark" | Tether, "its line comes out of the dark" |
  | Floor 10, the boss and its moves | The Midwife, Deliver, Cut the Cord | The Broodkeeper, Call the Brood, Cut the Line |
  | The Angler Rig, a fish part | Neither party consents. | Neither party was asked. |
  | Milk, in the status bar | visual-calculus, volition, physical-instrument, reaction-speed | sharp-eyes, patience, strong-arms, quick-hands |

  A dive saved by upstream's game in the middle of a fight still loads: the old
  names are looked up under the new ones (`src/dungeon/bestiary/mod.rs`).
- **Help** (`src/ui/notice.rs`, `src/commands.rs`, `src/app/`,
  `tests/help.rs`): `/help` shows the most useful commands and how to fish, and
  until the first command is typed the empty bar says so in gray.
- **State folder** (`src/vault/`, `tests/vault.rs`): the save is in
  `$XDG_STATE_HOME/fishtanks` (default `~/.local/state/fishtanks`; Windows
  `%LOCALAPPDATA%\fishtanks`) instead of the data folder. If there is none yet
  and upstream's folder has a game, it is copied once; the original stays.
- **Signals** (`src/closing.rs`): SIGINT and SIGQUIT save the game and tidy the
  terminal too, as SIGTERM and SIGHUP already did.
- **256 colors** (`src/color_depth.rs`, new; `src/main.rs`): where the terminal
  doesn't say it has truecolor, each color is the nearest of the 256.
- **Session log** (`src/session_log.rs`, `src/app/log.rs`, new; `src/main.rs`):
  `LOG_LEVEL=info fishtanks 2>fishtanks.log` has what was opened and when;
  `debug` adds keys and a line a second on where the game is.

## Packaging

- Upstream's workflows, their files in `.github`, and `dist-workspace.toml` are
  removed on this branch. `.gitignore` no longer hides `.md` and `.txt` files.
- `.github/workflows/asciiverse-release.yml` (new): av archives for Linux
  (static), macOS and Windows, on x86-64 and ARM64, plus SHA256SUMS, on a
  `*-av.*` tag. The tests run there too.
- `.github/workflows/asciiverse-smoke.yml`, `asciiverse/smoke-local.py`,
  `asciiverse/play-check.py` (new): hub's smoke test and a short play.
- `asciiverse/record-preview.sh`, `asciiverse/drive.py`,
  `asciiverse/castthin.py` (new): the catalog preview.
- `asciiverse/fishtanks.toml`, `.md`, `.cast` (new): the catalog manifest,
  store page and preview.
- `README.md`: how to install this edition and where its files are.
- `CLAUDE.md`, `PATCHES.md`, `UPSTREAM.md` (new): notes.
