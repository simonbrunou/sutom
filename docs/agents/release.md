# Build and release

## Build locally

Run `cargo xtask check` in the Nix shell. It runs rustfmt, Clippy on the host and WebAssembly targets, native tests, a release build and Chromium scenarios. See [the workflow](../../.forgejo/workflows/ci.yml) for the Docker checks on pull requests and pushes to `main`.

- `cargo xtask build` writes `build/`. An unset or empty `PUBLIC_SITE_URL` gives relative metadata URLs. For a public build use an HTTP or HTTPS origin, for example `https://sutom.sbrn.eu`.
- `BASE_PATH` defaults to empty. Try `BASE_PATH=/jeu cargo xtask serve` to preview a prefix. A prefixed deployment needs a host that mounts the output at that path. The production container serves the root.
- The [Dockerfile](../../Dockerfile) targets Linux x86-64. Both `check` and `runner` need a nonempty `PUBLIC_SITE_URL` build argument. The `builder` and `check` stages each fetch the locked crates before running their commands with external networking disabled. The builder makes the release files. The check mounts them read-only and runs `cargo xtask check --built`. Chromium runs without its sandbox. CI forces `check` to run again even when Docker reuses `builder`.
- Use plain `cargo xtask check` locally. It rebuilds the site. The Docker command `check --built` requires `build/index.html` and trusts the supplied files. It cannot tell whether a local build is stale.
- For binding upgrades, compare `wasm-bindgen --version` with `cargo tree --locked -p wasm-bindgen --depth 0`. Update the Docker archive and checksum, the `bindgen` URL in `flake.nix` and the Rust bindings together. Run `nix flake lock` to refresh the CLI pin. Regenerate `Cargo.lock` with Cargo.

## Production

Coolify must use the Dockerfile build pack on `main` with `PUBLIC_SITE_URL=https://sutom.sbrn.eu`. Keep port 80. The production server runs Caddy. The [Caddyfile](../../Caddyfile) asks caches to revalidate the home page and gives content-addressed assets a one-year lifetime. A missing path returns the French 404 with status 404.

Keep the Caddy build until the official image links `golang.org/x/net` v0.64.0 or later and `github.com/klauspost/compress` v1.20.2 or later. Check both with `docker run --rm caddy:2-alpine caddy build-info`. Remove the Alpine upgrade separately once the base ships BusyBox 1.37.0-r35 or later and OpenSSL 3.5.10-r0 or later.

## Test a local image

The workflow keeps its build output in the Docker cache. To run the production image, use the following block in the Nix shell with Docker Buildx available. It loads a local image, publishes a free loopback port and removes its own container and tag on exit.

```sh
bash <<'SH'
set -eu
export PUBLIC_SITE_URL=https://sutom.sbrn.eu
name="sutom-test-$(git rev-parse --short HEAD)-$$"
image="sutom-local:$name"
docker buildx build --target runner --build-arg PUBLIC_SITE_URL --load --tag "$image" .
trap 'docker image rm "$image"' EXIT
container=$(docker create --name "$name" --publish 127.0.0.1::80 "$image")
trap 'docker rm --force --volumes "$container"; docker image rm "$image"' EXIT
docker start "$container"
address=$(docker port "$container" 80/tcp)
curl --fail --silent --retry 5 --retry-delay 1 --retry-all-errors --max-time 5 "http://$address/health" || {
  docker logs "$container"
  exit 1
}
cargo xtask browser --port "${address##*:}"
SH
```

The suite runs against the container without rebuilding the app. It checks the home page, WebAssembly, dictionary, French 404 and game interactions. In `a_partial_draft_survives_reload`, Chromium uses 1 January 2024 in Paris. It submits `SALEP`, types `A.` after the given `S` and reloads. It erases the dot, types `LLE`, submits `SALLE` and checks that the next reload shows one win.

## After merge

1. Fetch `origin` and read `merge_commit_sha` on the merged Forgejo PR. Compare the merge tree with the reviewed tree using `git rev-parse <merge SHA>^{tree} <pushed SHA>^{tree}`.
2. Check CI on `main` even if the trees match. In the maintainer's shell run `python3 -I ~/.agents/skills/forgejo-issues/scripts/forgejo.py ci sutom --follow main` alone. Repeat on exit 3. Fix a failing run in a new PR.
3. Check `~/Projects/homelab-stacks/scripts/coolify-deploy-status.sh --no-health 33k9gghhdlx4kzdivylxuopr <merge SHA>`. Repeat on exit 3. Require exit 0.
4. Fetch [the production page](https://sutom.sbrn.eu/) and the assets its HTML names. Require 200 and HTML for the page, `application/wasm` and the WebAssembly magic bytes for the module, and a text word list for the dictionary. Confirm a missing path still returns 404.

For a rollback, revert through a reviewed PR. Keep the origin and the three [storage keys](domain.md#storage) intact so the previous release can read player data.
