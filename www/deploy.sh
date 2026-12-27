#!/bin/bash
# Puts the built website on the server.
#   HOST=user@server PORT=22 KEY=path ./deploy.sh preview   -> ~/radiopyra/preview (not public)
#   HOST=user@server PORT=22 KEY=path ./deploy.sh live      -> ~/domains/radiopyra.com
#   HOST=user@server PORT=22 KEY=path ./deploy.sh radiosure -> ~/domains/radiosure.eu
# Only our own files are replaced: public_html/db/ (station database) and
# public_html/app/ (announcement of new versions) stay as they are.
set -euo pipefail
cd "$(dirname "$0")"
case "${1:-}" in
  preview) root='radiopyra/preview'; web='public' ;;
  live) root='domains/radiopyra.com'; web='public_html' ;;
  radiosure) ;;
  *) sed -n 2,7p "$0"; exit 1 ;;
esac
test -s site/content/assets.json || { echo "run: npm run build"; exit 1; }
ssh=(ssh -o BatchMode=yes -p "${PORT:-22}" ${KEY:+-i "$KEY"} "$HOST")
if [ "$1" = radiosure ]; then
  files=$(mktemp -d)
  cp radiosure.eu/* radiosure.eu/.htaccess src/fonts/*.woff2 public/favicon.ico "$files"
  cp public/icon.svg "$files/pyra.svg"; cp src/img/og-pl.jpg "$files/og.jpg"
  tar -C "$files" -czf - . | "${ssh[@]}" "tar -C domains/radiosure.eu/public_html -xzf - --no-same-permissions && chmod 755 domains/radiosure.eu/public_html"
  rm -r "$files"
  echo "done: radiosure.eu"
  exit
fi
# new files first, the pages that mention them last; yesterday's assets
# stay a while for pages still open or cached (-m: their age counts from today)
tar -C public -czf - . | "${ssh[@]}" "mkdir -p '$root/$web' && tar -C '$root/$web' -xzmf - --no-same-permissions && chmod 755 '$root/$web'"
tar -C site --exclude=cache -czf - . | "${ssh[@]}" "set -e; cd '$root'; rm -rf site.new; mkdir site.new; tar -C site.new -xzf - --no-same-permissions
  if [ -d site/cache ]; then cp -a site/cache site.new/; fi
  rm -rf site.old; if [ -d site ]; then mv site site.old; fi; mv site.new site; rm -rf site.old
  find '$web/assets' -type f -mtime +30 ! -name .htaccess -delete"
echo "done: $root"
