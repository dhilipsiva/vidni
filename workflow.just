set positional-arguments
set shell := ["bash", "-euo", "pipefail", "-c"]

default:
    @just --justfile workflow.just --list

# Run a recipe from the project's Justfile in its development shell.
task recipe *args:
    @nix develop --command just --justfile Justfile -- "$@"

build: (task "build")

test: (task "test")

lint: (task "lint")

check: (task "check")

test-app: (task "test-app")

test-build: (task "test-build")

test-record: (task "test-record")

test-capture: (task "test-capture")

bundle: (task "bundle")

# Open the desktop app, optionally at a project relative to the caller.
app *args:
    @bash run-vidni.sh {{quote(invocation_directory())}} app "$@"

# Run any Vidni command with pinned media tools.
cli +args:
    @bash run-vidni.sh {{quote(invocation_directory())}} cli "$@"

# Record your own takes.
record project *args:
    @bash run-vidni.sh {{quote(invocation_directory())}} cli record "$@"

# Check cue status or use the interactive cue editor.
cues +args:
    @bash run-vidni.sh {{quote(invocation_directory())}} cli cues "$@"

# Ratify a project's script and inputs.
ratify project *args:
    @bash run-vidni.sh {{quote(invocation_directory())}} cli ratify "$@"

# Render ratified cuts with the owner's recorded voice.
final project *args:
    @bash run-vidni.sh {{quote(invocation_directory())}} cli final "$@"

# Approve a checked final release.
approve project *args:
    @bash run-vidni.sh {{quote(invocation_directory())}} cli approve "$@"
