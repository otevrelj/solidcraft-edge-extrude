![Edge Extrude · Osazení z hrany](docs/cover.svg)

# Edge Extrude for SolidCraft

[Český návod](README.cs.md) · [Build and test](BUILD.md) · [Release notes](CHANGELOG.md) · [MIT](LICENSE)

Pick one solid edge to add a rim, cut a groove or create a strip. A circle produces a ring, an arc produces a sector and a straight edge produces a rectangle. The linked sketch and extrusion stay in the SolidCraft timeline.

Download the [illustrated test checklist in Czech](docs/Test-Osazeni-4.0.2.html) and open the HTML file in a browser. It includes 24 checks for both language versions. Results stay in your browser.

## Install

1. Before release, follow the [build instructions](BUILD.md) to create **osazeni-4.0.2.zip**. Once released, download it from **Releases → Assets**. Leave it zipped. The source archive is for developers.
2. In SolidCraft Desktop, open **Preferences → Plugins → Install plugin…** and choose the ZIP. Alternatively, use **Install from URL…** with the public repository URL after the first stable release.
3. Review the requested permissions in the running app. Choose **Install** for a new installation or **Update** for an existing `osazeni` plugin, then click **OK**.
4. Open **Model → Plugins → Edge Extrude**. The second command, **Osazení z hrany**, runs the same tool in Czech. The host supplies the surrounding controls in its own language.

Tested with SolidCraft CLI 0.77.0 on Windows. The plugin needs no Python installation, network access or file permissions.

## First rim in a minute

Start with a **Ø40 × 12 mm** cylinder. Finish the sketch, then select the outer circular edge of its top face. Open the command and check that **Edge** contains one selection.

| 1 · Pick the upper rim | 2 · Preview the new lip |
| --- | --- |
| ![Cylinder before extrusion](docs/select.png) | ![Raised rim with the new faces in blue](docs/rim.png) |

Leave **Cut** off. Use **Width 2 mm**, **Height / depth 3 mm** and **Offset 0 mm**. Leave **Range** folded. Check the preview and click **Run**. The lip measures Ø40 outside and Ø36 inside. Change the original cylinder to Ø50 and the inside follows to Ø46.

Blue marks the new faces in these illustrations. The plugin leaves your body colour unchanged.

## Groove or shoulder?

![Dimensioned groove section showing the selected edge, radial offset, width and depth](docs/section-en.svg)

Use the same original cylinder for each example. Enable **Cut** to remove material. A positive offset moves the profile towards the centre of a circular edge.

| Groove · offset 5 mm | Shoulder · offset 0 mm |
| --- | --- |
| ![Annular groove](docs/groove.png) | ![Stepped outer edge](docs/shoulder.png) |
| Width 2 mm, depth 3 mm. The groove runs between Ø26 and Ø30. | Width 4 mm, depth 3 mm. A Ø32 boss remains. |

On an outward-flaring conical wall, a zero-offset cut extends the cutter beyond the wall to avoid leaving a thin lip. The allowance uses the draft and depth at creation. Recheck the outer edge if you later increase either one.

## Limit the length or angle

Expand **Range** at the bottom. Enter both values in **Start → End**. The default `0 – 0` means the whole edge. A zero on the right means the end of the edge. You can type a plain hyphen, e.g. `5 - 35`. Decimal commas and dots both work.

| Circular edge · degrees | Straight edge · millimetres |
| --- | --- |
| ![Raised 120 degree sector](docs/sector.png) | ![Strip stopping short of both ends](docs/strip.png) |
| Ø40 cylinder, **Cut** off, width 4, height 5, offset 0. Enter `30 - 150` for a 120° sector. | 24 × 40 × 10 mm block, top 40 mm edge, **Cut** off, width 4, height 5. Enter `5 - 35` for a 30 mm strip. |

The start comes from the model edge, not the mouse location. For an open arc, stay within its sweep. For a line, the two end gaps stay fixed. Stretch the 40 mm edge to 50 mm and the strip grows to 40 mm.

## If the preview looks wrong

- **Wrong side of a corner** — pick the adjacent **Planar face** on the same body. The strip follows that face. Adding extends outwards and cutting goes into the body.
- **No volume change** — check that the strip or ring touches the body. For cuts the tool must enter the material. The command rejects detached results.
- **Permission denied after an update** — reinstall the release ZIP in the running app and approve its current manifest.
- **After editing the base feature** — the projection tracks the source edge. Moving the sketch plane, splitting the edge or making the edge shorter than the end gaps may require recreating the feature. Splines and multiple edges are unsupported.

[SolidCraft plugin guide](https://github.com/tangency-labs/solidcraft/blob/main/docs/plugins.md) · [Third-party notices](THIRD_PARTY.txt)

Independent community plugin by 3D-Revolte.
