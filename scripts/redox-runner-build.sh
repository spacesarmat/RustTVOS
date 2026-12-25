#!/usr/bin/env bash
# Build the Redox guest self-test binary for x86_64-unknown-redox inside the
# Redox build container. Source tree is copied to /work/rusttvos (the container
# has the Redox cross toolchain and sysroot under /work/redox/prefix).
#
# Run from the project root with Docker available:
#   scripts/redox-runner-build.sh
#
# The binary is written to
#   /work/rusttvos/target/x86_64-unknown-redox/release/redox-runner-guest
set -euo pipefail

CONTAINER="${CONTAINER:-redox-m0-build2}"
REDOX_DIR="${REDOX_DIR:-/work/redox-m1-clean}"
PREFIX="/work/redox/prefix/x86_64-unknown-redox"

MSYS2_ARG_CONV_EXCL='*' docker exec "$CONTAINER" bash -lc "rm -rf /work/rusttvos && mkdir -p /work/rusttvos"
tar cf - --exclude=./target --exclude=./.git --exclude=./docs --exclude=./platforms . \
    | MSYS2_ARG_CONV_EXCL='*' docker exec -i "$CONTAINER" tar xf - -C /work/rusttvos

MSYS2_ARG_CONV_EXCL='*' docker exec "$CONTAINER" bash -lc "
set -euo pipefail
cd /work/rusttvos
export PATH=$PREFIX/sysroot/bin:\$PATH
export LD_LIBRARY_PATH=$PREFIX/clang-install/lib
export CARGO_TARGET_X86_64_UNKNOWN_REDOX_LINKER=$PREFIX/gcc-install/bin/x86_64-unknown-redox-gcc
export CARGO_PROFILE_RELEASE_OPT_LEVEL=s
export CARGO_PROFILE_RELEASE_STRIP=symbols
export CARGO_PROFILE_RELEASE_LTO=true
cargo build --target x86_64-unknown-redox --bin redox-runner-guest --release --locked
ls -l target/x86_64-unknown-redox/release/redox-runner-guest
sha256sum target/x86_64-unknown-redox/release/redox-runner-guest
"
