#!/bin/sh
set -eu

case "$#" in
    0) exec snipefx-cli info --empty --json ;;
    1) exec snipefx-cli commands --empty --filter "$1" --schemas --json ;;
    *) printf 'Usage: %s [command-filter]\n' "$0" >&2; exit 2 ;;
esac
