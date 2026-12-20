# Build and release

## Build locally

Run `cargo xtask check` in the Nix shell. It runs rustfmt, Clippy on the host and WebAssembly targets, native tests, a release build and Chromium scenarios. See [the workflow](../../.forgejo/workflows/ci.yml) for the Docker checks on pull requests and pushes to `main`.

- `cargo xtask build` writes `build/`. An unset or empty `PUBLIC_SITE_URL` gives relative metadata URLs. For a public build use an HTTP or HTTPS origin, for example `https://sutom.sbrn.eu`.
- `BASE_PATH` defaults to empty. Try `BASE_PATH=/jeu cargo xtask serve` to preview a prefix. A prefixed deployment needs a host that mounts the output at that path. The production container serves the root.
- The [Dockerfile](../../Dockerfile) targets Linux x86-64. Its production builder requires a nonempty `PUBLIC_SITE_URL` build argument. The `check` stage fetches the locked crates before running checks with external networking disabled. Chromium runs without its sandbox inside that build stage.
- For binding upgrades, compare `wasm-bindgen --version` with `cargo tree --locked -p wasm-bindgen --depth 0`. Update the CLI archive and checksum in Docker, the Nix lock and the Rust bindings together. Regenerate `Cargo.lock` with Cargo.

## Production

Coolify must use the Dockerfile build pack on `main` with `PUBLIC_SITE_URL=https://sutom.sbrn.eu`. Keep port 80. The production server runs Caddy. The [Caddyfile](../../Caddyfile) asks caches to revalidate the home page and gives content-addressed assets a one-year lifetime. A missing path returns the French 404 with status 404.

To test a package change, run the two Docker commands in the workflow with `PUBLIC_SITE_URL` exported. Check the home page, the WebAssembly content type, the dictionary and the 404 on a running image. Keep the Caddy dependency override until the official image includes `golang.org/x/net` v0.62.0 or later.

## After merge

1. Fetch `origin` and read `merge_commit_sha` on the merged Forgejo PR. Compare the merge tree with the reviewed tree using `git rev-parse <merge SHA>^{tree} <pushed SHA>^{tree}`.
2. Check CI on `main` even if the trees match. In the maintainer's shell run `python3 -I ~/.agents/skills/forgejo-issues/scripts/forgejo.py ci sutom --follow main` alone. Repeat on exit 3. Fix a failing run in a new PR.
3. Check `~/Projects/homelab-stacks/scripts/coolify-deploy-status.sh --no-health 33k9gghhdlx4kzdivylxuopr <merge SHA>`. Repeat on exit 3. Require exit 0.
4. Fetch [the production page](https://sutom.sbrn.eu/) and the assets its HTML names. Require 200 and HTML for the page, `application/wasm` and the WebAssembly magic bytes for the module, and a text word list for the dictionary. Confirm a missing path still returns 404.

For a rollback, revert through a reviewed PR. Keep the origin and the three [storage keys](domain.md#storage) intact so the previous release can read player data.
