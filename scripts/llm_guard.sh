#!/bin/bash
# Check that llm/ is exactly what its authors delivered: every file listed in
# llm/MANIFEST.sha256 with the right checksum, and no file that is not listed.
# Run before every build that ships the model.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root/llm"
if [ ! -f MANIFEST.sha256 ]; then
  others="$(find . -type f ! -name README.md ! -name '*.7z' ! -name '*.zip' ! -path './clips/*' ! -path './source/*' ! -path './audio/*' ! -name '*.m4a' | wc -l | tr -d ' ')"
  if [ "$others" != "0" ]; then echo "llm guard: files are present but there is no manifest" >&2; exit 1; fi
  echo "llm guard: nothing delivered yet"; exit 0
fi
shasum -a 256 -c MANIFEST.sha256 --quiet
listed="$(awk '{print $2}' MANIFEST.sha256 | sed 's#^\./##' | sort)"
present="$(find . -type f ! -name MANIFEST.sha256 ! -name README.md ! -name '*.7z' ! -name '*.zip' ! -path './clips/*' ! -path './source/*' ! -path './audio/*' ! -name '*.m4a' | sed 's#^\./##' | sort)"
if [ "$listed" != "$present" ]; then
  echo "llm guard: the files present are not the files in the manifest" >&2
  diff <(echo "$listed") <(echo "$present") >&2 || true
  exit 1
fi
echo "llm guard: $(echo "$present" | grep -c . ) file(s) match the manifest"
