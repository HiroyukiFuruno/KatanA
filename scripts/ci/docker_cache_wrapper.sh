#!/bin/sh
# trusted Docker検証では不変なregistryライブラリのコンパイル結果だけを共有する。
set -eu

if [ "${KATANA_DOCKER_CACHE_MODE:-disabled}" != trusted ]; then
    exec "$@"
fi

registry_root=${WORKSPACE_REGISTRY_SRC:-}
manifest=${CARGO_MANIFEST_DIR:-}
[ -n "$registry_root" ] || exec "$@"
case "$manifest" in
    "$registry_root"/index.crates.io-*/*) ;;
    *) exec "$@" ;;
esac

# プロジェクト自身、incremental、coverage は共有先に書き込まない。
if [ -n "${CARGO_PRIMARY_PACKAGE:-}${CARGO_LLVM_COV_TARGET_DIR:-}${CARGO_LLVM_COV_BUILD_DIR:-}${LLVM_PROFILE_FILE:-}" ]; then
    exec "$@"
fi
previous=
library=no
for argument do
    case "$argument" in
        incremental=*|-Cincremental=*|*instrument-coverage*) exec "$@" ;;
    esac
    case "$previous:$argument" in
        --crate-type:lib|--crate-type:rlib) library=yes ;;
    esac
    previous=$argument
done
if [ "$library" != yes ]; then
    exec "$@"
fi

exec /usr/local/cargo/bin/sccache "$@"
