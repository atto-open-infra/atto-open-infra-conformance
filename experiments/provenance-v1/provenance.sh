#!/bin/sh
# Disposable provider and reproducibility fixture, never a release signer.
set -eu
umask 077
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
revision=$(git rev-parse HEAD)
for build in one two; do
  mkdir "$work/$build"
  git show "$revision:experiments/provenance-v1/sample.rs" > "$work/$build/sample.rs"
  (cd "$work/$build" && rustc --edition=2021 -O --remap-path-prefix "$PWD"=/src sample.rs -o app)
done
cmp "$work/one/app" "$work/two/app"
cd "$work"
digest(){ sha256sum "$1" | cut -d' ' -f1; }
manifest(){
  printf 'policy=2\nsuite=%s\nkey=%s\nrevision=%s\nsource=%s\nartifact=%s\n' "$1" "$(digest "$2")" "$revision" "$(digest one/sample.rs)" "$(digest one/app)"
  rustc -Vv
}
verify(){
  case "$1" in ML-DSA-65|ED25519) ;; *) return 1 ;; esac
  manifest "$1" "$2" > expected
  cmp -s expected record && openssl pkeyutl -verify -pubin -inkey "$2" -rawin -in record -sigfile signature
}
for suite in ED25519 ML-DSA-65; do
  openssl genpkey -algorithm "$suite" -out secret
  openssl pkey -in secret -pubout -out "$suite.pub"
  manifest "$suite" "$suite.pub" > record
  openssl pkeyutl -sign -inkey secret -rawin -in record -out signature
  rm secret
  verify "$suite" "$suite.pub"
  if [ "$suite" = ML-DSA-65 ] && verify ML-DSA-65 ED25519.pub; then exit 1; fi
  if verify UNKNOWN "$suite.pub"; then exit 1; fi
  printf 'x' >> one/app
  if verify "$suite" "$suite.pub"; then exit 1; fi
  cp two/app one/app
  printf 'x' >> signature
  if verify "$suite" "$suite.pub" 2>/dev/null; then exit 1; fi
done
echo "reproducibility and provider policy checks passed"
