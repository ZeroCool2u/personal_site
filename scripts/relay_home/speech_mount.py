"""Print the home mount for a *verified* separate speech delivery. Read-only."""
import hashlib
import json
import re
import sys
from pathlib import Path


def render(folder):
    options = {}
    expected = {".mst1": "model", ".wasm": "wasm"}
    for row in (folder / "MANIFEST.sha256").read_text().splitlines():
        sha, name = row.split(maxsplit=1)
        name = name.removeprefix("*").removeprefix("./")
        path = folder / name
        if path.suffix not in expected:
            continue
        if not re.fullmatch(r"[A-Za-z0-9._-]+", name):
            raise ValueError(f"Expected a single safe file name, got {name}")
        part = expected[path.suffix]
        if part + "Url" in options:
            raise ValueError(f"Multiple {part} candidates, confirm a single model and engine")
        size = path.stat().st_size
        if not 0 < size <= 25 * 1024 * 1024:
            raise ValueError(f"{name} outside the site's size limits")
        if sha[:12] not in name or hashlib.sha256(path.read_bytes()).hexdigest() != sha:
            raise ValueError(f"{name} needs the correct checksum in its name and manifest")
        options[part + "Url"] = "/llm/speech/" + name
        options[part + "Sha256"] = sha
        options[part + "Bytes"] = size
    if len(options) != 6:
        raise ValueError("Expected a Wasm engine and a packed MST1 file")
    pair = json.dumps(options, sort_keys=True, separators=(",", ":"))
    snippet = Path(__file__).with_name("mount.html").read_text()
    return snippet.replace('data-relay="home"', f"""data-relay="home" data-speech='{pair}'""")


if __name__ == "__main__":
    print(render(Path(sys.argv[1])), end="")
