# syntax=docker/dockerfile:1.29

FROM rust:1.101.0-slim-bookworm@sha256:caa025454039d15b7ee1b7b546feda744fd691614fb9a9299c92b33459e0d7de AS tools
WORKDIR /app
RUN rustup target add wasm32-unknown-unknown
# The CLI and the wasm-bindgen crate use the same schema version.
ADD --checksum=sha256:98086fb6ceb07d67906c476c7d1ea86fa1a0c6b8ccf5d1023acdaf7088fec862 \
    https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.131/wasm-bindgen-0.2.131-x86_64-unknown-linux-musl.tar.gz /tmp/bindgen.tar.gz
RUN tar -xzf /tmp/bindgen.tar.gz -C /usr/local/bin --strip-components=1 \
    wasm-bindgen-0.2.131-x86_64-unknown-linux-musl/wasm-bindgen

FROM tools AS test-tools
RUN rustup component add clippy rustfmt \
    && apt-get update \
    && apt-get install -y --no-install-recommends chromium-headless-shell \
    && rm -rf /var/lib/apt/lists/*
# Debian's /usr/bin script leaves Chromium running when the test kills the script.
ENV CHROME=/usr/lib/chromium/chromium-headless-shell CHROME_NO_SANDBOX=1

FROM tools AS builder
ARG PUBLIC_SITE_URL
RUN test -n "$PUBLIC_SITE_URL" || { echo "PUBLIC_SITE_URL is empty: set it as a build argument" >&2; exit 1; }
COPY . .
RUN cargo fetch --locked
RUN --network=none cargo xtask build && cargo clean

FROM test-tools AS check
COPY . .
RUN cargo fetch --locked
# Exercise the release files that the runner stage copies. The mount is read-only.
RUN --network=none \
    --mount=type=bind,from=builder,source=/app/build,target=/app/build \
    cargo xtask check --built && cargo clean

# Check the stock image with `docker run --rm caddy:2-alpine caddy build-info`.
# Once it links x/net v0.64.0 or later and klauspost/compress v1.20.2 or
# later, remove this stage, the /caddy COPY and the version test below.
FROM caddy:2-builder-alpine AS caddy-builder
WORKDIR /src
RUN go mod init server \
  && go mod edit -require=github.com/caddyserver/caddy/v2@${CADDY_VERSION} \
       -require=golang.org/x/net@v0.64.0 -require=github.com/klauspost/compress@v1.20.2 \
  && go mod download github.com/caddyserver/caddy/v2 \
  && cp "$(go env GOMODCACHE)/github.com/caddyserver/caddy/v2@${CADDY_VERSION}/cmd/caddy/main.go" . \
  && go mod tidy \
  && CGO_ENABLED=0 go build -trimpath -ldflags '-w -s' -tags nobadger,nomysql,nopgx -o /caddy . \
  && go clean -cache -modcache \
  && setcap cap_net_bind_service=+p /caddy

FROM caddy:2-alpine AS runner
# Remove this upgrade once the base ships BusyBox 1.37.0-r35 or later
# and OpenSSL 3.5.10-r0 or later.
RUN apk upgrade --no-cache busybox busybox-binsh ssl_client libcrypto3 libssl3
COPY --from=caddy-builder /caddy /usr/bin/caddy
RUN test "$(caddy version | cut -d" " -f1)" = "$CADDY_VERSION"
COPY Caddyfile /etc/caddy/Caddyfile
COPY --from=builder /app/build /app/build
RUN caddy validate --config /etc/caddy/Caddyfile

EXPOSE 80
