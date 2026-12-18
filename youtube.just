set positional-arguments
set shell := ["bash", "-euo", "pipefail", "-c"]

default:
    @just --justfile youtube.just --list

# Connect a Google Desktop client, optionally with --client FILE.
connect *args:
    @bash run-vidni.sh {{quote(invocation_directory())}} cli youtube connect "$@"

# Show the channel and uploads for a project.
status project=".":
    @bash run-vidni.sh {{quote(invocation_directory())}} cli youtube --project "$1" status

playlists:
    @bash run-vidni.sh {{quote(invocation_directory())}} cli youtube playlists

# Set a default playlist for long, short or build.
remember group id:
    @bash run-vidni.sh {{quote(invocation_directory())}} cli youtube remember "$@"

# Create a playlist with Vidni's interactive confirmation.
create title *args:
    @bash run-vidni.sh {{quote(invocation_directory())}} cli youtube create "$@"

# Print an approved cut's upload form as JSON.
preview project cut: (upload project cut "--preview")

# Save an edited form without uploading.
save project cut file: (upload project cut "--form" file "--save")

# Submit an approved release using Vidni's original confirmation flow.
upload project cut *args:
    @if [[ "$2" == short ]]; then set -- "$@" --platform youtube-shorts; fi; \
        exec bash run-vidni.sh {{quote(invocation_directory())}} cli upload "$1" --cut "$2" "${@:3}"

refresh project release:
    @bash run-vidni.sh {{quote(invocation_directory())}} cli youtube --project "$1" refresh "$2"

visibility project release +args:
    @bash run-vidni.sh {{quote(invocation_directory())}} cli youtube --project "$1" visibility "${@:2}"

# Pass through any other arguments to 'vidni youtube'.
task +args:
    @bash run-vidni.sh {{quote(invocation_directory())}} cli youtube "$@"
