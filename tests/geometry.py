import json
import math
import sys
from math import pi
from pathlib import Path

from client import SC

entry = sys.argv[1] if len(sys.argv) > 1 else "extrude"
path = str(Path(__file__).resolve().parents[1] / "dist" / "osazeni")


manifest = json.loads((Path(path) / "plugin.json").read_text(encoding="utf-8"))
for command in manifest["runtime"]["entries"]:
    fields = command["input_schema"]["properties"]
    assert not {"flip", "reverse"}.intersection(fields)
    assert list(fields)[-2:] == ["face", "span"]


def new():
    return SC(path)


s = new()
r = s.cmd("plugin.inspect", path=path)
print("Testing", entry)
s.cmd("solid.box", length=20, width=10, height=5)


def apply(i=2, **kw):
    s.cmd("select.set", items=[dict(type="edge", body="Body1", index=i)])
    e = s.cmd("selection.get")["items"][0]
    item = {k: e[k] for k in ("type", "body", "index", "point")}
    return s.cmd(
        "plugin.run",
        path=path,
        approval=r["approval"],
        entry=entry,
        params=dict(edge=[item], **kw),
    )


for invalid in ["5 – 2", "0 – 15", "garbage", "NaN – 8"]:
    try:
        apply(span=invalid)
    except ValueError as ex:
        assert ("Neplatný rozsah" if entry == "osazeni" else "Invalid range") in str(
            ex
        ), str(ex)
    else:
        raise AssertionError
apply(span="1,0 – 8.0")


def check(field, L, expected):
    s.cmd("timeline.edit", feature=1, set={field: L})
    m = s.call("measure")["bodies"][0]
    print(field, L, m["volume_mm3"], expected)
    assert m["closed"] and abs(m["volume_mm3"] - expected) < 1e-5


for L in [16, 8, 10]:
    check("width", L, 100 * L + 6 * (L - 3))
s.close()
s = new()
s.cmd("solid.box", length=20, width=10, height=5)
f = next(
    f
    for f in s.call("body_topology", body="Body1")["faces"]
    if f["plane_normal"][2] > 0.99
)
apply(
    cut=True, face=[dict(type="face", body="Body1", index=f["index"], point=f["point"])]
)
for L in [16, 8, 10]:
    check("width", L, 94 * L)
s.close()
for cut, end in [(False, 360), (True, 90)]:
    s = new()
    s.cmd("solid.cylinder", radius=20, height=10)
    try:
        apply(offset=-5)
    except ValueError as ex:
        assert ("oddělený" if entry == "osazeni" else "detached") in str(ex)
    else:
        raise AssertionError
    assert s.call("measure")["bodies"][0]["kernel"]["shells"] == 1
    apply(cut=cut, span=f"0 - {end}")
    for rad in [25, 16, 20]:
        check(
            "radius",
            rad,
            pi * (10 * rad**2 + (-1 if cut else 1) * 3 * (4 * rad - 4) * end / 360),
        )
    s.close()


s = new()
R = 32.82115454147017
s.cmd("solid.cylinder", radius=R, height=27, base=[0, 0, -32])
apply(i=1, cut=True, offset=5, width=2, height=3)
for rad in [R, 35, 30]:
    check("radius", rad, pi * (27 * rad**2 - 3 * ((rad - 5) ** 2 - (rad - 7) ** 2)))
    assert s.cmd(
        "inspect.classify_points",
        body="Body1",
        points=[[rad - 6, 0, -31], [rad - 6, 0, -28]],
    )["results"] == [{"class": "outside"}, {"class": "inside"}]
s.close()
for angle in (360, 90):
    s = new()
    s.cmd("solid.cylinder", radius=34, height=27, base=[0, 0, -32])
    s.cmd(
        "solid.draft",
        body="Body1",
        angle=-2.5,
        faces=[[34, 0, -18]],
        neutral=dict(origin=[0, 0, -5], x_dir=[1, 0, 0], y_dir=[0, 1, 0]),
        pull=[0, 0, 1],
    )
    edges = s.call("body_topology", body="Body1")["edges"]
    i = next(
        e["index"] for e in edges if abs(e["mid"][2] + 32) < 1e-5 and e["length"] > 100
    )
    s.cmd("select.set", items=[dict(type="edge", body="Body1", index=i)])
    e = s.cmd("selection.get")["items"][0]

    before = s.call("measure")["bodies"][0]["volume_mm3"]
    apply(i, cut=True, width=5.7, height=2.8, span=f"0..{angle}")
    m = s.call("measure")["bodies"][0]
    R = e["radius"]
    q = 2.8 * math.tan(math.radians(2.5))
    expected = (
        before - pi * 2.8 * (R**2 + R * q + q * q / 3 - (R - 5.7) ** 2) * angle / 360
    )
    print(angle, m["volume_mm3"], expected)
    assert m["closed"] and abs(m["volume_mm3"] - expected) < 1e-4
    s.close()

# Chain a cut onto an open circular edge and resize the source.
s = new()
s.cmd("solid.cylinder", radius=20, height=10)
apply(width=2, height=3, span="10 – 280")
edges = s.call("body_topology", body="Body1")["edges"]
i = next(
    e["index"] for e in edges if abs(e["length"] - 30 * pi) < 1e-4 and e["mid"][2] > 12
)
apply(i, width=1, height=1, span="10 – 250", cut=True)
for rad in [25, 16, 20]:
    check(
        "radius",
        rad,
        pi * (rad**2 * 10 + (4 * rad - 4) * 3 * 0.75 - (2 * rad - 1) * 240 / 360),
    )
s.close()

# Switch the same upper edge between top and side without manually flipping.
for face_index, cut, span, offset, probe in [
    (4, False, "0 - 0", 0, [25, 20, 9]),
    (0, False, "0 - 0", 0, [23, 20, 11]),
    (4, True, "5 - 35", 0, [23, 20, 9]),
    (4, False, "0 - 0", 1, [25, 20, 8]),
]:
    s = new()
    s.cmd("solid.box", length=24, width=40, height=10)
    f = next(f for f in s.call("body_topology", body="Body1")["faces"]
             if f["index"] == face_index)
    apply(i=2, face=[dict(type="face", body="Body1", index=face_index, point=f["point"])],
          cut=cut, span=span, offset=offset)
    points = [probe]
    if cut:
        points.append([23, 2, 9])
    hits = s.cmd("inspect.classify_points", body="Body1", points=points)["results"]
    assert hits[0]["class"] == ("outside" if cut else "inside"), hits
    if cut:
        assert hits[1]["class"] == "inside", hits
    for length in (40, 50):
        delta = -6 * (length - 10) if cut else 6 * length
        check("width", length, 240 * length + delta)
    s.close()
