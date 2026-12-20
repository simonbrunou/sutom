# Sutom

[Play Sutom](https://sutom.sbrn.eu/). Guess the French word in six attempts. You get the first letter. Blue marks the right spot, yellow marks a letter elsewhere, and a dot holds a place while you think.

## Run locally

On x86-64 Linux with Nix flakes enabled, run these commands at the repository root.

```sh
nix develop . -c cargo fetch --locked
nix develop . -c cargo xtask serve
```

Open the loopback address that the second command prints. Stop the server with Ctrl+C. Each preview chooses a free port, so it has its own browser storage when the port changes.

## Make a change

Inside `nix develop`, pick the shortest check that covers the behavior.

| Goal | Command |
| --- | --- |
| Reproduce a game without a browser | `cargo xtask replay 0 SALEP SALLE` |
| Check scoring, saved games and puzzle order | `cargo test --locked -p sutom-game` |
| Find and run a Chromium scenario | `cargo xtask browser --list`, then `cargo xtask browser dictionary::` |
| Check the phone, tablet and desktop layouts | `cargo xtask browser layout::` writes PNGs to `target/browser/` |
| Run the checks before review | `cargo xtask check` |

The [contributor guide](AGENTS.md) maps each change to its code and tests. The [evaluation guide](docs/agents/evaluation.md) includes six public repair exercises and a procedure for testing agents on private cases.

## Ship the static site

The browser runs Rust compiled to WebAssembly. A small script applies the theme before paint and a module loads the generated bindings. The game stores progress and statistics in local storage.

`PUBLIC_SITE_URL=https://sutom.sbrn.eu cargo xtask build` produces `build/`. The [deployment guide](docs/agents/release.md) covers Docker, Caddy and verification. The [architecture decision](docs/adr/0001-rust-client.md) explains the split between the game, browser and build tools.

[GPLv3](LICENSE). DM Sans ships with its [SIL Open Font License](site/fonts/LICENSE.txt).
