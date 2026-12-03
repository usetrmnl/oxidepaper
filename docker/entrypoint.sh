#!/bin/sh
set -e

if [ "$1" = "serve" ]; then
    if [ "${DB_MIGRATE:-true}" != "false" ]; then
        /app/oxidepaper migrate --force
    fi
    exec /app/oxidepaper
fi

exec /app/oxidepaper "$@"
