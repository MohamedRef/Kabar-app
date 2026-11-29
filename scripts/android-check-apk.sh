#!/usr/bin/env bash
# Fails loudly if an APK lacks Kabar's Kotlin glue from android/ (share target,
# ML Kit OCR), i.e. if dx did not pick up the `#[manganis::ffi]` module.
set -euo pipefail
APK="${1:-}"

# Failures become annotations on GitHub, where job logs are hard to reach.
fail() {
  for line in "$@"; do
    if [ -n "${GITHUB_ACTIONS:-}" ]; then echo "::error::$line"; else echo "$line"; fi
  done
  exit 1
}

[ -f "$APK" ] || fail "No APK found from dx bundle"

# Read everything first: `producer | grep -q` under pipefail fails whenever
# grep stops early and the producer gets SIGPIPE.
dex="$(mktemp)"
trap 'rm -f "$dex"' EXIT
unzip -p "$APK" 'classes*.dex' >"$dex"
missing=0
for cls in app/kabar/ShareActivity app/kabar/PendingShare app/kabar/OcrBridge app/kabar/ImagePickActivity app/kabar/ExportSaveActivity app/kabar/UpdateInstaller app/kabar/UpdateNotice app/kabar/UpdateCheckJob app/kabar/PushBridge app/kabar/PushService app/kabar/SignInReturnActivity app/kabar/KabarFront; do
  if ! LC_ALL=C grep -aqF "L$cls;" "$dex"; then
    echo "Missing $cls in $APK"
    [ -n "${GITHUB_ACTIONS:-}" ] && echo "::error::Missing $cls in the APK"
    missing=1
  fi
done
if [ "$missing" -ne 0 ]; then
  fail "dx did not build android/ into the APK. See docs/RUN.md, 'Kotlin glue'."
fi
echo "Kotlin glue present: share target + ML Kit OCR"

# Launcher icon: Kabar's, not dx's default (crates/app/AndroidManifest.xml).
# aapt2 ships with the Android build-tools; skip quietly where it isn't on PATH.
if command -v aapt2 >/dev/null; then
  badging="$(aapt2 dump badging "$APK")"
  manifest="$(aapt2 dump xmltree --file AndroidManifest.xml "$APK")"
  # Compare resource ids, not file names: a release build shortens resource
  # paths (res/mipmap-anydpi-v26/ic_kabar_launcher.xml becomes res/Xy.xml).
  icon_id="$(grep -o 'android:icon([^)]*)=@0x[0-9a-f]*' <<<"$manifest" | sed -n '1s/.*=@//p')"
  resources="$(aapt2 dump resources "$APK")"
  kabar_id="$(grep -E '^ *resource 0x[0-9a-f]+ mipmap/ic_kabar_launcher( |$)' <<<"$resources" | awk 'NR == 1 {print $2}')"
  if [ -z "$icon_id" ] || [ "$icon_id" != "$kabar_id" ]; then
    fail "The APK's launcher icon is not Kabar's (manifest icon ${icon_id:-none}, ic_kabar_launcher ${kabar_id:-missing})." \
      "Check [application] android_manifest in crates/app/Dioxus.toml."
  fi
  grep -q "TTS_SERVICE" <<<"$manifest" || fail "The manifest lost its text-to-speech <queries> block."
  grep -q "REQUEST_INSTALL_PACKAGES" <<<"$manifest" || fail "The manifest lost REQUEST_INSTALL_PACKAGES (self-updates)."
  grep -q "dataExtractionRules" <<<"$manifest" && grep -q "fullBackupContent" <<<"$manifest" \
    || fail "The manifest lost its backup rules: Auto Backup would copy the update APK and audio, go over 25 MB and skip kabar.db (#370)."
  # singleTop is 1. A second MainActivity in one process crashes Kabar.
  grep -qE 'launchMode\([^)]*\)=(1|\(type 0x10\)0x1)( |$)' <<<"$manifest" || fail "MainActivity lost launchMode=singleTop: a second Kabar screen would crash the app."
  grep -q "windowSoftInputMode" <<<"$manifest" || fail "MainActivity lost windowSoftInputMode=adjustResize: the keyboard would cover the Check button."
  # A debuggable APK runs slower and lets anyone with USB read Kabar's data.
  if grep -q "^application-debuggable" <<<"$badging"; then
    fail "The APK is debuggable: build it with scripts/android-release-apk.sh."
  fi
  if grep -q "versionCode='1'" <<<"$badging"; then
    fail "The APK's versionCode is still dx's 1."
  fi
  echo "Launcher icon: Kabar's; TTS queries and backup rules present; release build ($(grep -o "versionCode='[0-9]*'" <<<"$badging"))"
fi

# Native libraries: arm64 only, stored uncompressed, because the manifest asks
# Android not to extract them (scripts/android-release-apk.sh).
libs="$(unzip -Z1 "$APK" | grep '^lib/.*[^/]$' || true)"
other="$(grep -v '^lib/arm64-v8a/' <<<"$libs" || true)"
[ -z "$other" ] || fail "The APK carries libraries for CPUs Kabar never runs on:" $other
methods="$(unzip -Zv "$APK" 'lib/*' | grep 'compression method' || true)"
if grep -q deflated <<<"$methods"; then
  fail "Native libraries are compressed; extractNativeLibs=false needs them stored."
fi
echo "Native libraries: arm64-v8a only, stored uncompressed"

# The background update check (UpdateCheckJob.kt) calls into Rust by its JNI
# name: the library must export it, or the job quietly does nothing.
if command -v readelf >/dev/null; then
  libdir="$(mktemp -d)"
  unzip -q -o "$APK" 'lib/arm64-v8a/*.so' -d "$libdir"
  syms="$(for so in "$libdir"/lib/arm64-v8a/*.so; do readelf --dyn-syms -W "$so"; done)"
  rm -rf "$libdir"
  for export in Java_app_kabar_UpdateCheckJob_check Java_app_kabar_UpdateCheckJob_shown; do
    grep -q "$export" <<<"$syms" \
      || fail "The native library doesn't export $export: the background update check can't reach Rust."
  done
  echo "Native exports for the background update check present"
fi
