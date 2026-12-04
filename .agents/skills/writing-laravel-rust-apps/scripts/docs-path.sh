#!/usr/bin/env sh
set -eu

host=$(rustc -vV | awk '/^host:/ { print $2 }')

meta=$(cargo metadata --format-version 1 --offline --filter-platform "$host" 2>/dev/null || cargo metadata --format-version 1 --filter-platform "$host")

printf '%s' "$meta" | python3 -c '
import json, os, sys
meta = json.load(sys.stdin)
resolve = meta["resolve"]
apps = [resolve["root"]] if resolve["root"] else meta["workspace_default_members"]
dependencies = {
    dep["pkg"]
    for node in resolve["nodes"] if node["id"] in apps
    for dep in node["deps"] if any(kind["kind"] is None for kind in dep["dep_kinds"])
}
frameworks = [
    pkg for pkg in meta["packages"]
    if pkg["name"] == "laravel-rust" and pkg["id"] in dependencies
]
if not frameworks:
    sys.exit("laravel-rust is not a direct dependency of the selected package(s)")
if len(frameworks) > 1:
    sys.exit("multiple direct laravel-rust packages found in the selected workspace members")
print(os.path.join(os.path.dirname(frameworks[0]["manifest_path"]), "docs"))
'
