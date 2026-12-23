#!/usr/bin/env bash
# Regenerates the FlatBuffers code for the boundary and save schemas (ADR-0001).
#
#   tools/gen-schema.sh            regenerate
#   tools/gen-schema.sh --check    regenerate into a temp dir and fail if the committed code differs
#
# Needs Python 3 and flatc 25.12.19 (matching the Rust `flatbuffers` runtime). Set FLATC to its
# path if it is not on PATH. Generated files are committed so ordinary builds never need flatc.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
flatc="${FLATC:-flatc}"
expected="25.12.19"
schema_dir="$root/kernel/crates/civ-schema/schema"
rust_out="$root/kernel/crates/civ-schema/src/generated"
ts_out="$root/web/src/schema/generated"
cpp_out="$root/kernel/crates/civ-schema/cpp"

version="$("$flatc" --version | awk '{print $3}')"
if [[ "$version" != "$expected" ]]; then
  echo "flatc $expected required, found $version ($flatc)" >&2
  exit 2
fi

generate() {
  local rust_dir="$1" ts_dir="$2" cpp_dir="$3"
  rm -rf "$rust_dir" "$ts_dir" "$cpp_dir"
  mkdir -p "$rust_dir" "$ts_dir" "$cpp_dir"
  "$flatc" --rust --gen-all -o "$rust_dir" "$schema_dir/tce_wire.fbs" "$schema_dir/tce_save.fbs"
  "$flatc" --ts --gen-all -o "$ts_dir" "$schema_dir/tce_wire.fbs"
  # C++ readers and builders of the boundary schema, for C++ hosts such as the Unreal plugin
  # (ADR-0005). They need the FlatBuffers runtime in commons/cpp/third_party/flatbuffers.
  "$flatc" --cpp --cpp-std c++17 --scoped-enums -o "$cpp_dir" "$schema_dir/tce_wire.fbs"
  # Committed generated code has no trailing whitespace. Apply that convention when generating,
  # too, so flatc's whitespace does not make otherwise identical output fail the exact check.
  python3 - "$rust_dir" "$ts_dir" "$cpp_dir" <<'PY'
from pathlib import Path
import sys
import time
for root in sys.argv[1:]:
    for path in Path(root).rglob('*'):
        if path.is_file():
            original = path.read_bytes()
            raw = original.replace(b'\r\n', b'\n')
            normalized = b'\n'.join(line.rstrip(b' \t') for line in raw.split(b'\n'))
            if normalized != original:
                # Replace instead of truncating a file just produced by flatc (Windows sync folders).
                temporary = path.with_name(path.name + '.normalized')
                temporary.write_bytes(normalized)
                for attempt in range(20):
                    try:
                        temporary.replace(path)
                        break
                    except PermissionError:
                        if attempt == 19:
                            raise
                        time.sleep(0.1)
PY
}

if [[ "${1:-}" == "--check" ]]; then
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  generate "$tmp/rust" "$tmp/ts" "$tmp/cpp"
  diff -r "$tmp/rust" "$rust_out" && diff -r "$tmp/ts" "$ts_out" && diff -r "$tmp/cpp" "$cpp_out" || {
    echo "generated schema code is stale: run tools/gen-schema.sh and commit the result" >&2
    exit 1
  }
  echo "generated schema code is up to date"
else
  generate "$rust_out" "$ts_out" "$cpp_out"
  echo "regenerated $rust_out, $ts_out and $cpp_out"
fi
