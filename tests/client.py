import json
import shutil
import subprocess


class SC:
    def __init__(self, package):
        args = ["--headless"]
        if package:
            args.extend(["--allow-path", package])
        self.p = subprocess.Popen(
            [shutil.which("solidcraft-cli") or "solidcraft-cli", "mcp", *args],
            stdin=-1,
            stdout=-1,
            stderr=None,
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        )
        self.i = 0
        self.rpc(
            "initialize",
            dict(
                protocolVersion="2025-03-26",
                capabilities={},
                clientInfo=dict(name="Osazeni", version="1"),
            ),
        )
        self.rpc("notifications/initialized", {}, True)

    def rpc(self, m, p, notice=False):
        self.i += 1
        d = dict(jsonrpc="2.0", method=m, params=p)
        if not notice:
            d["id"] = self.i
        self.p.stdin.write((json.dumps(d) + "\n").encode())
        self.p.stdin.flush()
        if notice:
            return
        while True:
            s = self.p.stdout.readline()
            if not s:
                raise RuntimeError("SolidCraft CLI closed unexpectedly.")
            r = json.loads(s)
            if r.get("id") == self.i:
                break
        if "error" in r:
            raise RuntimeError(r["error"])
        return r["result"]

    def call(self, n, **kw):
        r = self.rpc("tools/call", dict(name=n, arguments=kw))
        s = r["content"][0]["text"]
        if r.get("isError"):
            raise ValueError(s[:700])
        return json.loads(s)

    def cmd(self, id, **params):
        return self.call("call_command", id=id, params=params)

    def close(self):
        self.p.stdin.close()
        self.p.wait(timeout=10)
