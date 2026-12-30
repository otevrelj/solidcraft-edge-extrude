# Build and test

Use Rust stable with Cargo, Python 3.11+ and the SolidCraft desktop CLI on PATH. The Python scripts use only the standard library. Run the following in the repository root.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-tools --version 1.264.0 --locked
cargo build --locked --release --target wasm32-unknown-unknown
python tools/package.py
wasm-tools validate dist/osazeni/osazeni.wasm
solidcraft-cli plugin check dist/osazeni-4.0.2.zip
python tests/geometry.py extrude
python tests/geometry.py osazeni
```

On Linux and macOS, use `python3` if needed. The scripts start new headless SolidCraft processes. They never attach to an open model. They exercise plugin.run on the staged package, verify the volume and closure after edits, and cover a straight strip, an arc, an annular groove, a sector, a drafted cylinder and invalid ranges.

To regenerate the guide images, run `python tests/demo.py` on a machine with graphics support. This replaces the six example PNGs. The SVG artwork is maintained separately.

## Release contents

The plugin ID stays `osazeni` for 3.x upgrades. The WebAssembly component exports the same implementation for the English `extrude` and Czech `osazeni` entries. The optional `span` string replaces the separate numeric `start` and `end` inputs. Use `"span": "5 - 35"` to limit the profile. A missing span means the full edge.

The installer contains plugin.json, icons/rim.svg, osazeni.wasm, LICENSE and THIRD_PARTY.txt. Do not edit the installed folder by hand. Reinstall the ZIP and review permissions after a change.

## Maintainers

Keep Cargo.toml, Cargo.lock, plugin.json and the release tag in sync. Update THIRD_PARTY.txt when linked dependencies change. The workflow builds a downloadable Actions artifact for a version tag or manual run. It has read-only repository access. Unpack the artifact once to get the actual installer and checksum. Run the SolidCraft checks above and try both dialogs on the target desktop before marking a new version stable.

The reduced WIT command interface is adapted from [SolidCraft](https://github.com/tangency-labs/solidcraft/blob/main/crates/craft-plugin/wit/plugin.wit). See [the upstream license](docs/SolidCraft-MIT.txt).
