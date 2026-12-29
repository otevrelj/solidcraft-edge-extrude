"""Render the worked examples from the built plugin, in isolated documents."""

import math
from pathlib import Path

from client import SC

root = Path(__file__).resolve().parents[1]
package = str(root / "dist" / "osazeni")


def render(sc, name):
    out = root / "docs" / f"{name}.png"
    reply = sc.rpc(
        "tools/call",
        dict(
            name="screenshot",
            arguments=dict(
                path=str(out),
                width=780,
                height=560,
                view="iso",
                axes=False,
                grid=False,
                fit=True,
            ),
        ),
    )
    assert not reply.get("isError"), reply
    assert out.stat().st_size > 10000


def example(name, volume, **settings):
    sc = SC(str(root))
    try:
        approval = sc.cmd("plugin.inspect", path=package)["approval"]
        if name == "strip":
            sc.cmd("solid.box", length=24, width=40, height=10)
        else:
            sc.cmd("solid.cylinder", radius=20, height=12)
        sc.cmd("select.set", items=[dict(type="edge", body="Body1", index=2)])
        edge = sc.cmd("selection.get")["items"][0]
        if name == "rim":
            render(sc, "select")
        ref = {k: edge[k] for k in ("type", "body", "index", "point")}
        result = sc.cmd(
            "plugin.run",
            path=package,
            approval=approval,
            entry="extrude",
            params=dict(edge=[ref], **settings),
        )
        body = sc.call("measure")["bodies"][0]
        assert body["closed"] and abs(body["volume_mm3"] - volume) < 1e-4, body
        prefix = "F" + str(result["result"]["feature"]) + ":"
        faces = sc.call("body_topology", body="Body1")["faces"]
        spots = [f["point"] for f in faces if f["name"].startswith(prefix)]
        if spots:
            sc.cmd("appearance.assign", body="Body1", faces=spots, color="#168BCD")
        render(sc, name)
        print(name, round(volume, 3))
    finally:
        sc.close()


pi = math.pi
example("rim", pi * (4800 + 76 * 3), width=2, height=3)
example("groove", pi * (4800 - 56 * 3), width=2, height=3, cut=True, offset=5)
example("shoulder", pi * (4800 - 144 * 3), width=4, height=3, cut=True)
example("sector", pi * (4800 + 144 * 5 / 3), width=4, height=5, span="30 – 150")
example("strip", 24 * 40 * 10 + 4 * 5 * 30, width=4, height=5, span="5 – 35")
