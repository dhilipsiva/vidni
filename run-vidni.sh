#!/usr/bin/env bash
# Called from this checkout. Run from the original directory so project, client
# and upload-form paths mean the same thing as on the Vidni command line.
set -euo pipefail
exec nix develop --command bash -euo pipefail -c '
    caller=$1
    mode=$2
    shift 2
    export VIDNI_VOICES="${VIDNI_VOICES:-$VIDNI_PINNED_VOICES}"
    export VIDNI_BIN="$PWD/target/release/vidni"
    case "$mode" in
        app)
            cargo build --locked --release --target-dir target -p vidni-app -p vidni-cli
            export LD_LIBRARY_PATH="$VIDNI_WINDOW_LIBS${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
            program="$PWD/target/release/vidni-app"
            ;;
        cli)
            cargo build --locked --release --target-dir target -p vidni-cli
            program="$VIDNI_BIN"
            ;;
        *) exit 2 ;;
    esac
    cd "$caller"
    exec "$program" "$@"
' run-vidni "$@"
