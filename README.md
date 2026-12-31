# Aether Sections

[![License](https://img.shields.io/badge/license-Apache--2.0-5B43D6?style=flat-square)](LICENSE)

Section properties of structural steel sections from their nominal dimensions: area, second moments, moduli, torsion and warping
constants, shear centre and shear areas. A Rust library, the same library as a WebAssembly module for JavaScript, and a catalogue of
1,292 sections: 578 rolled I and 714 hollow ones.

**[Theory](docs/theory.md)** · **[How the values are checked](docs/verification.md)** · **[Contributing](CONTRIBUTING.md)** · **[Changes](CHANGELOG.md)**

- **The same bits everywhere.** Each property is evaluated in exact arithmetic and rounded to a double once. Native or in a browser, on
  any system, the answer has the same last digit.
- **Every formula is stated**, with its source, and with how far it is from the full theory of elasticity where it is an approximation.
- **It refuses dimensions that make no section,** and a rolled I or angle outside the proportions that its torsion formula was fitted to. The
  message names the reason.
- **Walls are taken as thin.** Torsion, warping, shear centre and shear areas of open and hollow sections come from the middle lines of the walls. No
  wall is refused for being thick: a table shows [how far off a thick one is](docs/theory.md#how-near-the-closed-forms-are).

![The eight kinds of section, their dimensions and their axes](docs/shapes.svg)

## Use it

### In JavaScript

```sh
npm install github:aethereng/sections#v0.4.0
```

In Node, as `section.mjs`:

```js
import { readFileSync } from 'node:fs'
import { initSync, section_properties } from '@aethereng/sections'

initSync({ module: readFileSync(new URL(import.meta.resolve('@aethereng/sections/aether_sections_bg.wasm'))) })

const ipe300 = { kind: 'i', h: 300, b: 150, t_w: 7.1, t_f: 10.7, r: 15 }
const { properties } = JSON.parse(section_properties(JSON.stringify(ipe300), 'mm'))

console.log(properties.I_y)      // 83561091.85847975 mm⁴
console.log(properties.W_pl_y)   // 628355.8864607274 mm³
console.log(properties.I_T)      // 199186.91786049947 mm⁴
```

In a browser the module fetches its own file from beside itself. A bundler finds it by the package's name; a page without one needs an import map, or the
path to `pkg/aether_sections.js`:

```js
import init, { section_properties } from '@aethereng/sections'
await init()
```

### In Rust

```toml
[dependencies]
aether-sections = { git = "https://github.com/aethereng/sections", tag = "v0.4.0" }
```

```rust
use aether_sections::{Shape, build_in};

fn main() -> Result<(), String> {
    let section = build_in("CHS 168.3x8", &Shape::Chs { d: 168.3, t: 8.0 }, "mm")?;
    for (name, value) in section.named() {
        println!("{name} = {value}");
    }
    Ok(())
}
```

## Shapes

A shape is its `kind` and its dimensions. In JSON it is written `{"kind": "i", "h": 300, ...}`. The dimensions may be in `mm`, `cm`, `m`, `in` or
`ft`; the properties, and the lengths in a message, are always in mm.

| Kind | Section | Dimensions |
| --- | --- | --- |
| `i` | Doubly symmetric I | depth `h`, flange width `b`, web `t_w`, flange `t_f`, root radius `r` (0 for a welded I) |
| `rect` | Solid rectangle | width `b`, depth `h` |
| `circle` | Solid round bar | diameter `d` |
| `chs` | Circular hollow section | outer diameter `d`, wall `t` |
| `rhs` | Rectangular hollow section | outer width `b`, outer depth `h`, wall `t`, outside corner radius `r` (0 for sharp corners); `box: true` for one built up of plates |
| `u` | Plain channel | depth `h`, flange width `b`, web `t_w`, flange `t_f` |
| `c` | Cold-formed lipped channel | depth `h`, flange width `b`, wall `t`, lip `g` |
| `l` | Plain angle | leg along z `h`, leg along y `b`, each over the corner; thickness `t`, root radius `r` (0 for a sharp root) |

> [!IMPORTANT]
> **A radius that you leave out is 0.** `i` without `r` is a welded I: an IPE 300 loses 4 % of its area so, and 22 % of its torsion constant. Any other
> dimension left out is refused.

A shape is refused, with a message that says why, where

- its dimensions make no section: a length at or below 0, walls that leave no void, a radius that leaves no flat beside it, lips that meet;
- it is a rolled I whose `t_w/t_f` or `r/t_f` no rolled section of the catalogue has, or an angle whose `r/t` is above 2: the formula for the
  torsion constant is a fit, and is not taken past the sections it was made for. Some light real sections fall outside, as the HE 200 AA with
  `r/t_f` = 2.25. They are refused whole; the calls [further down](#the-other-calls) still answer for them.

## Properties

| Name | Unit | Property | Kinds |
| --- | --- | --- | --- |
| `A` | mm² | Area | all but `c` |
| `I_y`, `I_z` | mm⁴ | Second moments of area about y and z; an angle's, about axes along its legs | all but `c` |
| `W_el_y`, `W_el_z` | mm³ | Elastic section moduli | `i` `rect` `circle` `chs` `rhs` `u` |
| `W_pl_y`, `W_pl_z` | mm³ | Plastic section moduli | `i` `rect` `circle` `chs` `rhs` `u` |
| `I_T` | mm⁴ | Saint-Venant torsion constant | all |
| `I_w` | mm⁶ | Warping constant; 0 for an angle, whose middle lines do not warp | `i` `u` `c` `l` |
| `y_o`, `z_o` | mm | How far the shear centre lies from the centroid, towards −y and towards −z | `u` `c` `l`; `z_o`: `l` |
| `A_s_y`, `A_s_z` | mm² | Shear areas for the **stiffness** of a beam: the stiffness along y is `G·A_s_y` | all |
| `A_vy`, `A_vz` | mm² | Plain shear areas for a **design check**: `2·b·t_f` and `h_w·t_w`, the least that EN 1993-1-1 6.2.6(3) gives | `i` `u` |
| `A_w` | mm² | Web area by the overall depth, `h·t_w`, as AISC 360 takes it | `i` `u` |
| `A_gross`, `I_y_gross`, `I_z_gross`, `W_el_y_gross` | | The gross section of a lipped channel, with nothing left out for local buckling | `c` |
| `I_u`, `I_v` | mm⁴ | Second moments about the principal axes u (major) and v (minor) | `l` |
| `I_yz` | mm⁴ | Product of inertia about the axes along the legs | `l` |
| `alpha` | rad | The angle from y to u, turning y towards z | `l` |
| `W_el_u`, `W_el_v` | mm³ | Elastic section moduli about u and v | `l` |
| `A_s_u`, `A_s_v` | mm² | Shear areas for the stiffness, along u and v | `l` |

> [!IMPORTANT]
> An angle bends about u and v, which are turned from its legs by `alpha`. A beam that takes two second moments and no product of inertia takes
> `I_u` and `I_v`. In Rust, `Section::on_principal_axes` gives any kind of section this way.

**The shear centre** is the point `y = −y_o`, `z = −z_o` from the centroid. To place it on a drawing you need the centroid. A channel's lies
`b − I_z/W_el_z` from the back of its web. An angle's lies `y_o + t/2` and `z_o + t/2` from the backs of its legs.

**`A_vz` is not the shear area of a profile table.** For a rolled section the clause also counts the fillets and a part of the flanges, and a table prints
that value: 2,568 mm² for an IPE 300, where `A_vz` is 1,978. A check with `A_vz` is on the safe side.

[The theory page](docs/theory.md) states the formula of each and
[how near it is](docs/theory.md#how-near-the-closed-forms-are).

## The catalogue

| File | Family | Entries | Dimensions from |
| --- | --- | --- | --- |
| `ipe` | IPE | 21 | British Steel, CEISD:ENG:042020 |
| `he` | HE A, B and M | 71 | British Steel, CEHSD:ENG:072026 |
| `ub` | UB | 135 | British Steel, CUBD:ENG:072026 |
| `uc` | UC | 62 | British Steel, CUCD:ENG:072026 |
| `w` | W | 289 | AISC Shapes Database v16.0 |
| `hss-rect` | Rectangular and square HSS | 1,049 | AISC Shapes Database v16.0 |
| `hss-round` | Round HSS | 378 | AISC Shapes Database v16.0 |

`catalogue/<file>.dims.yaml` holds each section's designation and dimensions as its document prints them, with a note where a row differs from the
document and why. Two radii are no printed dimension: the root radius of a W section is `k_des − t_f`, and the outside corner of an HSS is twice its wall.

`catalogue/<file>.json` holds the same dimensions with the properties computed from them, all but the shear areas `A_s_y` and `A_s_z`, which the library gives.
No published property is copied. An HSS section stands there twice, on its design wall and, under its name with `nominal wall` added, on its nominal wall. So
the seven files hold 2,005 entries.

```js
import { readFileSync } from 'node:fs'

const file = new URL(import.meta.resolve('@aethereng/sections/catalogue/ipe.json'))
const { sections } = JSON.parse(readFileSync(file, 'utf8'))
const section = sections.find((s) => s.id === 'IPE 300')
section.plate_dims           // { h: 300, b: 150, t_w: 7.1, t_f: 10.7, r: 15 }
section.properties.A.value   // 5381.201652942296
```

The `plate_dims` of a rolled I are the dimensions of its shape. Those of an HSS are named as the AISC tables name them, `H`, `B`, `t` and `r` or `D` and `t`, and
are in inches: write them as `h`, `b` and `d` to pass them to `section_properties`.

## The other calls

All but `rhs_warping` take a shape and build no section, so they also answer for a rolled I whose torsion constant would be refused.

| Rust | JavaScript | What it gives |
| --- | --- | --- |
| `check(&shape)` | `shape_check(shape, unit)` | Nothing where the dimensions make a section, else the refusal |
| `fibre_moment(&shape, pole)` | `fibre_moment(shape, unit, pole_y, pole_z)` | `I_n = ∫ρ⁴ dA − (∫ρ² dA)² / A` about a pole, a length to the sixth: how a member stiffens as it twists far |
| `wagner(&shape, shear_centre)` | `wagner(shape, unit, y0, z0)` | Wagner's coefficients `[beta_y, beta_z]`, two lengths, which lateral buckling needs |
| `rhs_warping(b, h, t)` | | The warping constant of a rectangular tube, a length to the sixth. It takes the three lengths as they are and refuses none |
| `outline(&shape)` | | Closed loops about the centroid, to draw or to clip by |
| `principal_turn`, `principal_outline`, `principal_fibre_moment`, `principal_wagner` | | The same on the principal axes |

**Units.** In JavaScript the answers are in mm. In Rust these calls take no unit and answer in the shape's own.

**The pole and the shear centre** are points from the centroid, in the shape's own unit. So the section's own shear centre goes in with its sign turned, and
from mm to that unit:

```js
const channel = JSON.stringify({ kind: 'u', h: 200, b: 80, t_w: 6, t_f: 10 })
const { y_o } = JSON.parse(section_properties(channel, 'mm')).properties   // 53.00334266169154
wagner(channel, 'mm', -y_o, 0)   // [211.05730710738163, 0]
```

In JavaScript a shape is passed as JSON text, and a refusal is thrown as an `Error`.

## Build and test

You need Rust through [rustup](https://rustup.rs), which installs the compiler that `rust-toolchain.toml` names,
[wasm-pack](https://github.com/wasm-bindgen/wasm-pack), and Node 20 or later.

```sh
npm test             # the Rust tests, then the same values through the WebAssembly module
npm run check        # formatting, clippy, file lengths, notices, and pkg/ against a fresh build
npm run build:wasm   # writes pkg/, which is committed
```

[CONTRIBUTING.md](CONTRIBUTING.md) says what goes with a change.

## Versions

Versions follow semantic versioning, one number for the crate and the npm package, each on a git tag. Before 1.0 a minor version may change a
name or a value. A change of the last digit of a property is a change of a value, and the [changelog](CHANGELOG.md) names it.

## Licence

Apache-2.0: see [LICENSE](LICENSE) and [NOTICE](NOTICE). The built module holds crates of other authors, listed in
[THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).

Made by [Aether Engineering](https://aethereng.com) for its structural solver Quintus and its design checker Etere.
