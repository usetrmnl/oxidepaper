#!/bin/sh
# Sets up OxidePaper with Docker Compose, without cloning the repository.
#   curl -fsSL https://raw.githubusercontent.com/usetrmnl/oxidepaper/main/install.sh | sh
#   curl -fsSL https://raw.githubusercontent.com/usetrmnl/oxidepaper/main/install.sh | sh -s -- --without-transform
set -eu

dir=${OXIDEPAPER_DIR:-oxidepaper}
ref=${OXIDEPAPER_REF:-main}
base_url=${OXIDEPAPER_BASE_URL:-https://raw.githubusercontent.com/usetrmnl/oxidepaper/$ref}
image=${OXIDEPAPER_IMAGE:-ghcr.io/usetrmnl/oxidepaper:latest}
compose_file=compose.yaml

for arg in "$@"; do
    case $arg in
        --without-transform) compose_file=compose.without-transform.yaml ;;
        -h | --help)
            echo "Usage: install.sh [--without-transform]"
            echo "Environment: OXIDEPAPER_DIR (default: oxidepaper), OXIDEPAPER_REF (default: main), OXIDEPAPER_IMAGE,"
            echo "             APP_URL and APP_PORT (skip the prompts)"
            exit 0
            ;;
        *)
            echo "Unknown option: $arg" >&2
            exit 1
            ;;
    esac
done

fail() {
    echo "Error: $*" >&2
    exit 1
}

command -v docker > /dev/null 2>&1 || fail "Docker is not installed: https://docs.docker.com/get-docker/"
docker compose version > /dev/null 2>&1 || fail "Docker Compose v2 is not available (docker compose)."

download() {
    if command -v curl > /dev/null 2>&1; then
        curl -fsSL "$1" -o "$2"
    elif command -v wget > /dev/null 2>&1; then
        wget -qO "$2" "$1"
    else
        fail "curl or wget is required."
    fi
}

# Reads from the terminal, since stdin is the piped script.
ask() {
    printf '%s [%s]: ' "$1" "$2" > /dev/tty
    read -r answer < /dev/tty || answer=
    echo "${answer:-$2}"
}

mkdir -p "$dir"
cd "$dir"

echo "Downloading $compose_file into $(pwd)/compose.yaml"
download "$base_url/$compose_file" compose.yaml.tmp
mv compose.yaml.tmp compose.yaml

if [ -f .env ]; then
    echo "Keeping the existing .env"
else
    download "$base_url/.env.docker.example" .env.tmp

    app_port=${APP_PORT:-8000}
    app_url=${APP_URL:-}
    if [ -z "$app_url" ] && (: < /dev/tty) 2> /dev/null; then
        app_port=$(ask "Port to publish OxidePaper on" "$app_port")
        app_url=$(ask "URL your TRMNL devices reach OxidePaper at" "http://localhost:$app_port")
    fi
    app_url=${app_url:-http://localhost:$app_port}

    echo "Generating APP_KEY with $image"
    app_key=$(docker run --rm --pull missing "$image" key:generate --show | tr -d '\r')
    case $app_key in
        base64:*) ;;
        *) fail "could not generate APP_KEY: $app_key" ;;
    esac

    token=
    if [ "$compose_file" = compose.yaml ]; then
        token=$(od -An -tx1 -N32 /dev/urandom | tr -d ' \n')
    fi

    umask 077
    awk -v app_key="$app_key" -v app_url="$app_url" -v app_port="$app_port" -v token="$token" '
        /^APP_KEY=/ { print "APP_KEY=" app_key; next }
        /^APP_URL=/ { print "APP_URL=" app_url; next }
        /^APP_PORT=/ { print "APP_PORT=" app_port; next }
        /^TRANSFORM_RUNNER_TOKEN=/ { print "TRANSFORM_RUNNER_TOKEN=" token; next }
        { print }
    ' .env.tmp > .env
    rm .env.tmp
    echo "Wrote .env with a fresh APP_KEY. Back it up: without it, encrypted data can't be read."
fi

docker compose pull
docker compose up -d

app_url=$(awk -F= '/^APP_URL=/ { print substr($0, index($0, "=") + 1) }' .env)

cat << EOF

OxidePaper is running. Open ${app_url:-http://localhost:8000} and finish the setup wizard.

  Directory:  $(pwd)
  Settings:   .env (edit, then run: docker compose up -d)
  Update:     docker compose pull && docker compose up -d
  Logs:       docker compose logs -f app

Devices need APP_URL to be an address they can reach, not localhost.
Back up the storage volume, which holds the database and rendered screens.
EOF
