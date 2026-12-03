#!/usr/bin/env bash
# Builds the Kabar web app (docs/WEB.md) into target/web/kabar: a static site
# (index.html, kabar.js, kabar_bg.wasm, pack/0.., sw.js) any static host can serve.
#   scripts/web/build.sh            release build
#   scripts/web/build.sh --dev      faster, unoptimised
# Needs the wasm32 target (rust-toolchain.toml) and wasm-bindgen-cli at the
# same version as Cargo.lock's wasm-bindgen; wasm-opt (binaryen) is used when
# it is installed.
# adapted from batna-app main: scripts/web/build.sh
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
profile=web-release
[[ "${1:-}" == "--dev" ]] && profile=dev
out="$root/target/web/kabar"
want=$(awk '/^name = "wasm-bindgen"$/{getline; gsub(/version = |"/, ""); print; exit}' Cargo.lock)
have=$(wasm-bindgen --version 2>/dev/null | awk '{print $2}')
if [[ "$have" != "$want" ]]; then
  echo "wasm-bindgen-cli $want is needed (found '${have:-none}'): cargo install wasm-bindgen-cli@$want --locked" >&2
  exit 1
fi
# build.rs writes the content into kabar-app's OUT_DIR as content.bundle
# instead of the wasm; cargo names that folder in its JSON messages.
bundle=$(cargo build -p kabar-app --bin kabar --target wasm32-unknown-unknown \
  --no-default-features --features web --profile "$profile" --message-format=json-render-diagnostics |
  python3 -c '
import json, sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "build-script-executed" and "#kabar-app@" in m.get("package_id", ""):
        print(m["out_dir"] + "/content.bundle")
' | tail -1)
[[ -f "$bundle" ]] || { echo "content.bundle not found (cargo didn't report kabar-app's build script)" >&2; exit 1; }
dir=$([[ $profile == dev ]] && echo debug || echo "$profile")
rm -rf "$out" && mkdir -p "$out"
wasm-bindgen --target web --no-typescript --out-dir "$out" --out-name kabar \
  "target/wasm32-unknown-unknown/$dir/kabar.wasm"
if [[ $profile != dev ]] && command -v wasm-opt >/dev/null; then
  wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-reference-types \
    "$out/kabar_bg.wasm" -o "$out/kabar_bg.wasm"
fi
cp web/manifest.webmanifest web/_headers "$out/"
cp assets/export/web/favicon-32.png assets/export/web/icon-192.png assets/export/web/icon-512.png \
  assets/export/web/maskable-512.png "$out/"
# Ship the update UI from the same study-shell revision as the app.
shell_manifest=$(cargo metadata --format-version 1 --filter-platform wasm32-unknown-unknown |
  python3 -c 'import json,sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "study-shell"))')
shell_web="$(dirname "$shell_manifest")/web"
cp "$shell_web/web-update.mjs" "$shell_web/web-update.css" "$shell_web/web-pack.mjs" "$out/"
# The content ships as pack/0, pack/1, ... (20 MiB each), which index.html
# fetches in parallel and joins (study-shell), so no file nears the limit.
parts=$(python3 "$shell_web/split-pack.py" "$bundle" "$out")
sed "s|__PACK_PARTS__|$parts|" web/index.html > "$out/index.html"
# The service worker keeps exactly this build's files: its name is their
# hash, so any change makes a new worker the browser installs in the background.
files=$(cd "$out" && find . -type f ! -name _headers ! -name index.html | sed 's|^\./||' | sort)
build=$(cd "$out" && { sha256sum index.html $files; sha256sum < "$root/web/sw.js"; } | sha256sum | cut -c1-16)
list=$(printf '"./"'; for f in $files; do printf ', "./%s"' "$f"; done)
sed -e "s|__BUILD__|$build|" -e "s|\"__FILES__\"|$list|" web/sw.js > "$out/sw.js"
echo "Kabar web: $out ($(du -sh "$out" | cut -f1))"
# Cloudflare's static assets refuse any file over 25 MiB: fail here, before a
# deploy, past 24 MiB, and warn from 20 MiB (study-shell check-assets.py).
# Dev builds are unoptimised and never deployed.
[[ $profile == dev ]] || python3 "$shell_web/check-assets.py" "$out"
