#!/usr/bin/env sh
set -eu

host=$(rustc -vV | awk '/^host:/ { print $2 }')

meta=$(cargo metadata --format-version 1 --offline --filter-platform "$host" 2>/dev/null || cargo metadata --format-version 1 --filter-platform "$host")

printf '%s' "$meta" | python3 -c '
import json, os, re, subprocess, sys, tempfile
from pathlib import Path

packages = json.load(sys.stdin)["packages"]
package = next((pkg for pkg in packages if pkg["name"] == "laravel-rust"), None)
if package is None:
    sys.exit("laravel-rust package not found in cargo metadata")

root = Path(package["manifest_path"]).parent
docs = root / "docs"
if (docs / "documentation.md").is_file():
    print(docs)
    sys.exit(0)

vcs = root / ".cargo_vcs_info.json"
if not vcs.is_file():
    sys.exit(f"No framework guides or packaged source revision found in {root}")
revision = json.loads(vcs.read_text())["git"]["sha1"]
if not re.fullmatch("[0-9a-f]{40}", revision):
    sys.exit(f"Invalid framework source revision in {vcs}")

cache = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache") / "laravel-rust" / "docs"
docs = cache / revision
if not (docs / "documentation.md").is_file():
    cache.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=cache) as staging:
        archive = Path(staging) / "framework.tar.gz"
        url = f"https://codeload.github.com/laravel/rust-framework/tar.gz/{revision}"
        source = Path(f"rust-framework-{revision}") / "docs"
        try:
            subprocess.run(["curl", "-fsSL", "-o", archive, url], check=True)
            subprocess.run(["tar", "-xzf", archive, str(source)], cwd=staging, check=True)
        except subprocess.CalledProcessError:
            sys.exit(f"Could not fetch framework guides from {url}")

        guides = Path(staging) / source
        if not (guides / "documentation.md").is_file():
            sys.exit(f"Framework guide index missing from {url}")
        try:
            guides.rename(docs)
        except OSError:
            # Another invocation may have populated the cache during the download.
            if not (docs / "documentation.md").is_file():
                raise

print(docs)
'
