#!/usr/bin/env sh
set -eu

host=$(rustc -vV | awk '/^host:/ { print $2 }')

meta=$(cargo metadata --format-version 1 --offline --filter-platform "$host" 2>/dev/null || cargo metadata --format-version 1 --filter-platform "$host")

# Node is already required for the frontend, so the script needs nothing else installed.
printf '%s' "$meta" | node -e '
const path = require("node:path");
const meta = JSON.parse(require("node:fs").readFileSync(0, "utf8"));
const pkg = meta.packages.find((pkg) => pkg.name === "laravel-rust" && !meta.workspace_members.includes(pkg.id));
if (!pkg) {
    console.error("laravel-rust package not found in cargo metadata");
    process.exit(1);
}
console.log(path.join(path.dirname(pkg.manifest_path), "docs"));
'
