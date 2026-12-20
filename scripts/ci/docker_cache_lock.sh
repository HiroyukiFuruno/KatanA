#!/bin/sh
set -eu

if [ "${KATANA_DOCKER_CACHE_TRUSTED:-}" != 1 ] || [ "${KATANA_DOCKER_CACHE_MODE:-}" != trusted ] ||
   [ -n "${CI:-}${GITHUB_ACTIONS:-}${RUSTC_WORKSPACE_WRAPPER:-}" ] ||
   [ -n "${CARGO_BUILD_RUSTC_WRAPPER:-}${CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:-}" ] ||
   [ "${RUSTC_WRAPPER:-}" != /app/scripts/ci/docker_cache_wrapper.sh ] ||
   [ "${SCCACHE_DIR:-}" != /var/cache/katana-rust/objects ]; then
    echo 'trusted Docker cache rejects CI, unapproved paths and custom wrappers' >&2
    exit 64
fi

exec 9>/var/cache/katana-rust/.lock
if ! flock -n 9; then
    echo 'Docker dependency cache is busy; running without shared cache' >&2
    unset KATANA_DOCKER_CACHE_MODE SCCACHE_DIR SCCACHE_CACHE_SIZE SCCACHE_SERVER_UDS RUSTC_WRAPPER
    exec "$@"
fi

# この起動が所有するソケットだけを使い、サーバー終了まで排他を維持する。
sockdir=$(mktemp -d)
export SCCACHE_SERVER_UDS="$sockdir/server.sock"
sccache --start-server
trap 'sccache --stop-server >&2' EXIT
"$@" &
child=$!
trap 'kill -TERM "$child" 2>/dev/null || :; wait "$child" || :; exit 143' TERM INT
wait "$child"
