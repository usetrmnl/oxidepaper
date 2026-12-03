# syntax=docker/dockerfile:1

ARG RUST_VERSION=1.99
ARG NODE_VERSION=24
ARG LIQUID_VERSION=0.3.0

# Frontend assets ------------------------------------------------------------
FROM node:${NODE_VERSION}-trixie-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm ci --no-audit --no-fund
COPY tsconfig.json vite.config.ts ./
COPY resources resources
COPY public public
RUN npm run build

# Chrome, installed by Puppeteer for the target platform --------------------
FROM node:${NODE_VERSION}-trixie-slim AS chrome
ARG PUPPETEER_BROWSERS_VERSION=3
ARG CHROME_VERSION=stable
RUN apt-get update && apt-get install -y --no-install-recommends unzip && rm -rf /var/lib/apt/lists/*
RUN --mount=type=cache,target=/root/.npm \
    npx -y @puppeteer/browsers@${PUPPETEER_BROWSERS_VERSION} install chrome-headless-shell@${CHROME_VERSION} --path /opt/puppeteer \
    && mv /opt/puppeteer/chrome-headless-shell/*/chrome-headless-shell-linux* /opt/chrome \
    && test -x /opt/chrome/chrome-headless-shell

# Rust binary ----------------------------------------------------------------
FROM rust:${RUST_VERSION}-slim-trixie AS builder
RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config clang libclang-dev libmagickwand-7.q16-dev \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
# .cargo/config.toml points build-dir at a shared host cache; keep it inside the cache mount instead.
ENV CARGO_BUILD_BUILD_DIR=/app/target CARGO_TERM_COLOR=always
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/app/target,sharing=locked \
    cargo build --release --locked \
    && install -D target/release/oxidepaper /out/oxidepaper

FROM bnussbau/trmnl-liquid-cli:${LIQUID_VERSION} AS liquid

# Runtime --------------------------------------------------------------------
FROM debian:trixie-slim AS runtime

COPY --from=chrome /opt/chrome /opt/chrome

# Chrome's deb.deps lists full Chrome's desktop dependencies (GTK, cups, xdg-utils...). Headless shell links only these.
# libgbm1 depends on Mesa's GPU backend (LLVM, ~180 MB), which Chrome never loads with --headless --disable-gpu,
# so only the library itself is unpacked. trmnl-liquid-cli is built against musl.
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates tzdata fontconfig fonts-liberation musl libmagickwand-7.q16-10 \
        libasound2t64 libatk-bridge2.0-0t64 libatk1.0-0t64 libatomic1 libatspi2.0-0t64 libdbus-1-3 libdrm2 libexpat1 \
        libglib2.0-0t64 libnspr4 libnss3 libwayland-server0 libx11-6 libxcb1 libxcomposite1 libxdamage1 \
        libxext6 libxfixes3 libxi6 libxkbcommon0 libxrandr2 libxrender1 \
    && cd /tmp && apt-get download libgbm1 && dpkg-deb -x libgbm1_*.deb / && rm libgbm1_*.deb && ldconfig \
    && rm -rf /var/lib/apt/lists/* /var/cache/apt/* /var/log/apt /var/log/dpkg.log \
    && ! (cd /opt/chrome && ldd chrome-headless-shell *.so | grep "not found") \
    && /opt/chrome/chrome-headless-shell --version

RUN groupadd --system --gid 1000 oxidepaper \
    && useradd --system --uid 1000 --gid oxidepaper --home-dir /app --shell /usr/sbin/nologin oxidepaper

WORKDIR /app
COPY --from=liquid /usr/local/bin/trmnl-liquid-cli /usr/local/bin/trmnl-liquid-cli
# trmnl-liquid-cli is a tebako bundle that unpacks and executes its Ruby runtime on first run. Unpack it at build
# time, so it runs from the image rather than from /tmp, which is a noexec tmpfs in compose.
ENV TEBAKO_HOME=/opt/tebako
RUN echo '{}' > /tmp/context.json \
    && echo '{{ "ok" | upcase }}' | trmnl-liquid-cli --markup-file - --context-file /tmp/context.json | grep -q OK \
    && rm /tmp/context.json
COPY --from=builder /out/oxidepaper /app/oxidepaper
COPY --from=assets /app/public /app/public
COPY resources/views /app/resources/views
COPY docker/entrypoint.sh /app/docker/entrypoint.sh
RUN mkdir -p storage/app/public storage/logs && chown -R oxidepaper:oxidepaper storage

ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    LOG_CHANNEL=stderr \
    LOG_LEVEL=info \
    HOME=/tmp \
    CHROME_PATH=/opt/chrome/chrome-headless-shell \
    CHROME_NO_SANDBOX=true \
    DEPLOY_VARIANT=docker \
    TRMNL_LIQUID_PATH=/usr/local/bin/trmnl-liquid-cli \
    DB_CONNECTION=sqlite \
    DATABASE_URL="sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000" \
    SESSION_DRIVER=database \
    CACHE_STORE=database \
    QUEUE_CONNECTION=sync \
    BROADCAST_CONNECTION=log \
    FILESYSTEM_DISK=local \
    INERTIA_SSR=false

USER oxidepaper
VOLUME ["/app/storage"]
EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=30s --retries=3 \
    CMD ["bash", "-c", "exec 3<>/dev/tcp/127.0.0.1/${SERVER_PORT} && printf 'GET /up HTTP/1.0\\r\\n\\r\\n' >&3 && head -n1 <&3 | grep -q ' 200 '"]

ENTRYPOINT ["/app/docker/entrypoint.sh"]
CMD ["serve"]
