"""Offline checks for the drawings, copy and JSON examples. No site access."""
import json
from pathlib import Path

root = Path(__file__).resolve().parent
assert __debug__

def read(name):
    return (root / name).read_bytes().decode("ascii")

words = json.loads(read("words.json"))
views = json.loads(read("examples.json"))
marks = {"lit": "*", "dark": "o", "unknown": "X"}
assert words["marks"] == marks
assert words["links"] == {"pull": "Pull the ring", "release": "Let go of the ring"}
routes = {"lit": "/index.json?h=Ss&ring=1", "dark": "/index.json?h=Rr&ring=1",
          "unknown": "/index.json?ring=1"}
assert set(views) == {"/index.json", *routes.values()}
plots = {}
for name, address in {"wire": "/index.json", **routes}.items():
    src = read(name + ".txt")
    lines = src.splitlines()
    assert src == "\n".join(lines) + "\n"
    assert all(row and row.isprintable() and row == row.rstrip() for row in lines)
    assert max(map(len, lines)) == 32
    assert all(len(row) + len(row) - len(row.lstrip()) == 32 for row in lines)
    plots[name] = lines
    obj = views[address]["ring"]
    down = name != "wire"
    assert obj["pulled"] is down
    assert obj["drawing"] == src[:-1]
    assert obj["caption"] == words["captions"][name]
    assert obj["label"] == words["links"]["release" if down else "pull"]
    assert all(0 < len(obj[k]) <= 72 for k in ("caption", "label"))
    href = obj["links"]
    assert href["pull"] == (address if down else routes["unknown"])
    released = {"lit": "/index.json?h=Ss", "dark": "/index.json?h=Rr"}.get(name, "/index.json")
    assert href["release"] == released
    assert released + ("&" if "?" in released else "?") + "ring=1" == href["pull"]
    if not down:
        assert len(lines) == 6 and set(href) == {"pull", "release"}
        assert obj["windows"] is None and obj["windowState"] is None
        continue
    assert href == {**routes, "pull": address, "release": released}
    assert len(lines) == 17
    assert lines[:2] == plots["wire"][:2] and lines[-4:] == plots["wire"][-4:]
    assert obj["windowState"] == name
    win = obj["windows"]
    assert win["rows"] == [8, 9, 10] and win["columns"] == [9, 12, 15, 16, 19, 22]
    actual = {(y, x) for y, row in enumerate(lines) for x, c in enumerate(row)
              if c in marks.values()}
    expected = {(8, 15), (8, 16), (9, 9), (9, 15), (9, 16), (9, 22)}
    expected.update((10, x) for x in win["columns"])
    assert actual == expected and all(lines[y][x] == marks[name] for y, x in actual)
    assert win["cells"] == [[name if (y, x) in actual else None for x in win["columns"]]
                            for y in win["rows"]]
    assert ("(##)" in lines[4]) == (name == "lit")
    assert ("/  ||  \\" in lines[5]) == (name == "lit")
    print(name, "12 windows, drawing and cells agree")
print("4 views, 32 columns, same wire and loop, labels and example links verified")
