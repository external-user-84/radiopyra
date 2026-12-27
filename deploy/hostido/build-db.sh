#!/bin/bash
# RadioPyra – daily station database build, run by cron on the web server.
#
# Downloads the Radio-Browser.info directory, builds fresh.pyra, signs it with
# the server key and publishes manifest.json(.sig) + fresh-*.pyra.zst into
# the public db/ folder. A failed step leaves the previously published
# database in place (pyra-builder refuses to write suspiciously small
# databases, and the manifest is replaced last).
#
# Layout (outside the web root):
#   ~/radiopyra/bin/pyra-builder   static Linux build of tools/pyra-builder
#   ~/radiopyra/keys/server.secret signing key (chmod 600, never published)
#   ~/radiopyra/keys/server.pub    public key, embedded in the app
#   ~/radiopyra/work/              downloaded JSON and the built database
#   ~/radiopyra/logs/build.log     log (last 2000 lines kept)
# The website searches a copy of the database in its own folder, because its
# PHP may not read anything outside the domain (open_basedir).
set -uo pipefail

BASE="$HOME/radiopyra"
PUB="${RADIOPYRA_PUBLISH_DIR:-$HOME/domains/radiopyra.com/public_html/db}"
WEB_DB="${RADIOPYRA_WEB_DB:-$HOME/domains/radiopyra.com/data/stations.pyra}"
BIN="$BASE/bin/pyra-builder"
LOG="$BASE/logs/build.log"
mkdir -p "$BASE/work" "$BASE/logs" "$PUB"

log() { echo "$(date -u +%Y-%m-%dT%H:%M:%SZ) $*" >> "$LOG"; }

# Never run twice at the same time.
exec 9>"$BASE/work/.lock"
if ! flock -n 9; then
    log "already running, skipped"
    exit 0
fi

run() {
    "$BIN" "$@" >> "$LOG" 2>&1
}

# The copy appears under its final name only when complete.
copy_for_website() {
    mkdir -p "$(dirname "$WEB_DB")" \
        && cp "$BASE/work/fresh.pyra" "$WEB_DB.tmp" \
        && mv "$WEB_DB.tmp" "$WEB_DB"
}

log "=== start"
if run fetch --out "$BASE/work/rb-stations.json" \
    && run build --input "$BASE/work/rb-stations.json" --out "$BASE/work/fresh.pyra" \
    && run pack --db "$BASE/work/fresh.pyra" --secret-key "$BASE/keys/server.secret" --out-dir "$PUB" --keep 3 \
    && run verify --dir "$PUB" --public-key "$BASE/keys/server.pub"; then
    copy_for_website 2>> "$LOG" || log "the copy for the website failed"
    log "=== done"
    status=0
else
    log "=== FAILED (previous database stays published)"
    status=1
fi

tail -n 2000 "$LOG" > "$LOG.tmp" && mv "$LOG.tmp" "$LOG"
exit $status
