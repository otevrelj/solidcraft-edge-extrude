"""Create the single GitHub release asset. Run from the repository root."""

import hashlib
import json
import subprocess
import sys
import zipfile
from pathlib import Path

root = Path(__file__).resolve().parents[1]
manifest = json.loads((root / "plugin.json").read_text(encoding="utf-8"))
name = manifest["id"]
version = manifest["version"]
target = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else root / "target"
out = root / "dist"
package = out / name
package.mkdir(parents=True, exist_ok=True)
module = manifest["runtime"]["module"]
subprocess.run(
    [
        "wasm-tools",
        "component",
        "new",
        str(target / "wasm32-unknown-unknown/release" / module),
        "-o",
        str(package / module),
    ],
    check=True,
)
files = ["plugin.json", "icons/rim.svg", "LICENSE", "THIRD_PARTY.txt", module]
for key in files[:-1]:
    dest = package / key
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_bytes((root / key).read_bytes())
asset = out / f"{name}-{version}.zip"
with zipfile.ZipFile(asset, "w") as archive:
    for key in files:
        archive.writestr(
            zipfile.ZipInfo(key),
            (package / key).read_bytes(),
            compress_type=zipfile.ZIP_DEFLATED,
        )
checksum = hashlib.sha256(asset.read_bytes()).hexdigest()
(out / f"{asset.name}.sha256").write_text(
    f"{checksum}  {asset.name}\n", encoding="ascii"
)
print(asset, checksum)
