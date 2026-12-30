# Changelog

## 4.0.2

- Removed Reverse extrusion and Flip strip side from both dialogs. Select an adjacent planar face to orient a strip.

## 4.0.1

- Straight strips now default to the inside of the selected planar face, including side walls. Flip strip side reverses that choice.

## 4.0.0

- English and Czech commands in one SolidCraft package, with a custom theme-aware icon.
- Edge selection and frequently used dimensions come first. Range is the last, initially folded section.
- **API change** — replace the old `start` and `end` numbers with one string, e.g. `"span": "10 - 60"`. Decimal dots and commas are accepted.
- Added illustrated guides and headless geometry tests for both languages.

## 3.0.2

- Extended zero-offset cuts through outward-flaring conical walls.

## 3.0.1

- Corrected the extrusion direction on the bottom face of cylinders.

## 3.0.0

- Added the native SolidCraft command and linked both ends of straight strips to the selected edge.
