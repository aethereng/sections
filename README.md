# aether-sections

Section properties of structural steel sections, computed from their nominal plate dimensions: a
Rust library, the same library built to WebAssembly for JavaScript, and the catalogue of rolled
sections it is held to.

Every property is evaluated in exact rational arithmetic from the binary values of the dimensions
(π taken as a 51-digit decimal) and rounded once to the nearest double. The one exception is the
exponential sum in a solid rectangle's torsion constant, taken in 256-bit fixed point to within
2⁻²³⁸ before the same single rounding (ζ(5) taken as a 51-digit decimal). The result does not depend
on the order of the arithmetic or on the platform, so the native library and the WebAssembly module
return the same bits.

## What the repository holds

| Path | What it is |
| --- | --- |
| `crates/aether-sections/` | The library: the shape vocabulary, the builders and their tests. |
| `crates/aether-sections-wasm/` | The WebAssembly build: a section's properties (JSON in, JSON out), a shape's check, its fibre moment and its Wagner coefficients. |
| `catalogue/` | Rolled sections by family, each with its dimensions and computed properties. |
| `catalogue/SOURCE.json` | The commit of the reference the catalogue is copied from, and each file's sha256. |
| `vectors/` | Golden vectors: the reference's value of every property, as IEEE-754 bits; `beyond.json`, this library's value of each property the reference has none of. |
| `scripts/gen_vectors.py` | Writes or checks `catalogue/` and `vectors/` against the reference. |
| `tests/wasm.test.mjs` | The golden vectors and `beyond.json` run through the WebAssembly build. |

## Shapes

A shape is its `kind` and its dimensions. In JSON it is written `{"kind": "i", "h": 300, ...}`.

| Kind | Section | Dimensions |
| --- | --- | --- |
| `i` | Doubly symmetric I | depth `h`, flange width `b`, web `t_w`, flange `t_f`, root radius `r` (0 for a welded I) |
| `rect` | Solid rectangle | width `b`, depth `h` |
| `circle` | Solid round bar | diameter `d` |
| `chs` | Circular hollow section | outer diameter `d`, wall `t` |
| `rhs` | Rectangular hollow section | outer width `b`, outer depth `h`, wall `t`, outside corner radius `r` (0 for sharp corners), `box: true` for one built up of plates |
| `u` | Plain channel | depth `h`, flange width `b`, web `t_w`, flange `t_f` |
| `c` | Cold-formed lipped channel | depth `h`, flange width `b`, wall `t`, lip `g` |

Dimensions may be given in `mm`, `cm`, `m`, `in` or `ft`. Each is taken to mm by one multiplication
before the section is built.

Some dimensions are refused, with a message that says why: a rolled I whose `t_w/t_f` or `r/t_f`
lies outside the span of the catalogue's rolled I sections, over which its torsion constant is
taken (`ROLLED_I_T_W_OVER_T_F`, `ROLLED_I_R_OVER_T_F`); a box section with a corner radius; a tube
corner radius below the wall or too large to leave a flat on each wall; a lipped channel whose depth
is not above its wall; and an unknown unit.

## Properties

The properties are in mm units.

| Name | Unit | Property |
| --- | --- | --- |
| `A` | mm² | Area |
| `I_y`, `I_z` | mm⁴ | Second moments of area about the y (major) and z (minor) axes |
| `W_el_y`, `W_el_z` | mm³ | Elastic section moduli |
| `W_pl_y`, `W_pl_z` | mm³ | Plastic section moduli |
| `I_T` | mm⁴ | St-Venant torsion constant |
| `I_w` | mm⁶ | Warping constant |
| `A_vz` | mm² | Web shear area (EN 1993-1-1 6.2.6(3), for a design check's shear resistance) |
| `A_vy` | mm² | Flange shear area (EN 1993-1-1 6.2.6(3), for a design check's shear resistance) |
| `A_w` | mm² | Web area by the overall depth |
| `y_o` | mm | Distance from the centroid to the shear centre |
| `A_s_y` | mm² | Timoshenko shear area for a shear force along y: a beam element's shear stiffness is `G·A_s_y` |
| `A_s_z` | mm² | Timoshenko shear area for a shear force along z: a beam element's shear stiffness is `G·A_s_z` |

Each kind writes the properties it has, and every kind also writes `A_s_y` and `A_s_z`:

| Kind | Properties |
| --- | --- |
| `i` | `A`, `I_y`, `I_z`, `W_el_y`, `W_el_z`, `W_pl_y`, `W_pl_z`, `I_T`, `I_w`, `A_vz`, `A_vy`, `A_w` |
| `rect` | `A`, `I_y`, `I_z`, `W_el_y`, `W_el_z`, `W_pl_y`, `W_pl_z`, `I_T` |
| `circle` | `A`, `I_y`, `I_z`, `W_el_y`, `W_el_z`, `W_pl_y`, `W_pl_z` |
| `chs`, `rhs` | the same, and `I_T` |
| `u` | `A`, `I_y`, `I_z`, `W_el_y`, `W_el_z`, `W_pl_y`, `W_pl_z`, `I_T`, `A_vz`, `A_vy`, `I_w`, `y_o`, `A_w` |
| `c` | `A_gross`, `I_y_gross`, `I_z_gross`, `W_el_y_gross`, `I_T`, `I_w`, `y_o` |

The lipped channel's area, second moments and elastic modulus are those of its gross section.

A rectangle's `I_T` is Saint-Venant's series for a solid rectangle, the Wood Handbook's
`K = h b³ / φ` (FPL-GTR-282, eq. 9-11), with `b` and `h` read either way round.

The Timoshenko shear areas are the shear correction factor of the shear strain energy at Poisson's
ratio 0, `A_s = Q²/∫τ² dA`, for every kind (Gruttmann and Wagner 2001, "Shear correction factors in
Timoshenko's beam theory for arbitrary shaped cross-sections", Universität Karlsruhe, Institut für
Baustatik, Mitteilung 6, eqs. (20) and (21), p. 5). At Poisson's ratio 0 that factor equals Cowper's
shear coefficient (Cowper 1966, "The shear coefficient in Timoshenko's beam theory", J. Appl. Mech.
33, 335-340), and no material constant enters.

* A solid takes the closed form: a rectangle 5/6·A (Cowper eq. (34), p. 338), a round bar 6/7·A
  (eq. (32), p. 337).
* A thin-walled kind takes the integral on its wall's centreline, `A_s = Q²/∫q²/t ds` with `q` the
  shear flow of equilibrium, in closed form. The centreline from the dims: an I's flanges at
  ±(h − t_f)/2; a channel's web at t_w/2 from its back, with flanges b − t_w/2 long; an RHS's
  (b − t) × (h − t); a CHS's diameter d − t; a lipped channel's notional widths h − t, b − t and
  g − t/2. A root or corner radius does not enter.
* An I's `A_s_y` is 5/6·2·b·t_f and a CHS's areas are 0.5·A. The I's along z and the RHS's equal
  Cowper's Fig. 3 (p. 339) at Poisson's ratio 0.

`crates/aether-sections/src/timoshenko.rs` gives each form. They are distinct from `A_vy` and
`A_vz`: on an I, `A_s_y` is 5/6 of `A_vy`. The reference's property bag carries no Timoshenko
shear area, so the catalogue files hold none; the vectors hold both for every section.

## A shape's check, fibre moment, Wagner coefficients and outline

Four calls each take one thing from a shape and build no section, so a rolled I outside the
catalogue's span, whose torsion constant `build` refuses, still has them. Their axes: y along the
flange width `b`, z along the depth `h`, a channel's flanges running from its web towards +y. Each
formula is homogeneous in the lengths, so a shape given in any one length unit with the unit `mm`
returns its values in that unit's powers.

| Call | Unit | What it gives |
| --- | --- | --- |
| `check` | | Whether the dimensions make a section: every length above 0; a wall that leaves a void short of its opposite wall; an I's `t_w + 2r` below `b` and `2(t_f + r)` below `h`; a tube's corner radius at least its wall and short of the flat on each wall, and none on a box; a channel's web below `b` and two flanges below `h`; a lipped channel's lip longer than its wall and two lips below `h`. A refusal names the dimension. `build` does not call it. |
| `fibre_moment(shape, pole)` | mm⁶ | `I_n = ∫ r⁴ dA − I_p² / A` about the pole, given from the centroid, `r` the distance from the pole and `I_p = ∫ r² dA`: the stiffness of a twisted member's fibres stretching, `E I_n τ⁴ / 8` at twist rate `τ`. |
| `wagner(shape, shear_centre)` | mm | `beta_y = ∫ y (y² + z²) dA / I_z − 2 y0` and `beta_z = ∫ z (y² + z²) dA / I_y − 2 z0`, the integrals about the centroid and the shear centre `(y0, z0)` given from it. |
| `outline(shape)` | mm | Closed loops about the centroid, an outer one counter-clockwise and a hole clockwise: 24 chords to a circle and 3 to a fillet or a rounded corner, each point on the true arc. |
| `rhs_warping(b, h, t)` | mm⁶ | A rectangular hollow section's warping constant from Bredt's shear flow on its sharp mid-line, `bm = b − t`, `hm = h − t`: `t bm² hm² (bm − hm)² / (24 (bm + hm))`. A corner radius does not enter. |

`fibre_moment` and `wagner` are exact: each kind is a signed sum of rectangles and quarter discs (an
I's root fillet is the r × r square less its quarter disc, a tube's rounded corner the same), every
integral a closed form in the dimensions and the 51-digit π, and each value rounded once. The pole
and the shear centre are the caller's. Every kind is symmetric about its y axis, so its shear centre
lies on it: `z0 = 0`. The outline's polygon is for drawing and clipping; its area and second moments
differ from the shape's by the slivers between each chord and its arc.

## The catalogue

`catalogue/` holds seven families of rolled sections: HE, IPE, UB, UC and W sections, and round and
rectangular hollow sections. Each family is a pair of files: `<family>.dims.yaml` gives each
section's designation and dimensions, and `<family>.json` gives its plate dimensions and computed
properties.

The files are a byte copy of the reference's catalogue at the commit `catalogue/SOURCE.json` names,
which also records each file's sha256. A test holds every property the catalogue states to the
value this library computes from the same dimensions, bit for bit.

## Use

From JavaScript, in a browser, where the module fetches `aether_sections_bg.wasm` from beside itself:

```js
import init, { section_properties } from '@aethereng/sections'

await init()
const shape = { kind: 'chs', d: 168.3, t: 8 }
const { kind, geometry_type, properties } = JSON.parse(section_properties(JSON.stringify(shape), 'mm'))
```

In Node, instantiate the module from its bytes:

```js
import { readFileSync } from 'node:fs'
import { initSync, section_properties } from '@aethereng/sections'

initSync({ module: readFileSync(new URL(import.meta.resolve('@aethereng/sections/aether_sections_bg.wasm'))) })
```

A refusal is thrown as an `Error` carrying its message. `shape_check(shape, unit)` throws the check's
refusal and returns nothing for a section; `fibre_moment(shape, unit, pole_y, pole_z)` returns
`I_n`, and `wagner(shape, unit, y0, z0)` returns `[beta_y, beta_z]` as a `Float64Array`, the pole and
the shear centre in the shape's unit.

From Rust:

```rust
use aether_sections::{Shape, build_in};

let s = build_in("CHS 168.3x8", &Shape::Chs { d: 168.3, t: 8.0 }, "mm")?;
for (name, value) in s.named() {
    println!("{name} = {value}");
}
```

## Build and test

The build needs Rust through rustup, which installs the compiler `rust-toolchain.toml` names and its
WebAssembly target; [wasm-pack](https://rustwasm.github.io/wasm-pack/); and Node 20 or later.

```sh
npm run build:wasm   # the WebAssembly module, written to pkg/
npm test             # the Rust tests, then the golden vectors through the WebAssembly module
npm run check        # rustfmt, clippy (no function over 100 lines), no source file over 1,000 lines,
                     # and pkg/ rebuilt equal to the committed pkg/
```

pkg/ is committed, so a dependency on this repository by its git commit carries the module. A
change to the crates is committed with the pkg/ that `npm run build:wasm` writes for it;
`npm run check:pkg` builds the module again into `target/pkg-check` and compares each file byte for
byte with pkg/ at HEAD. The module's panic messages hold source paths, written with the build
system's separators and with the dependencies' paths taken below the cargo home, so the comparison
holds on the operating system that built the committed pkg/.

`npm run test:rust` and `npm run test:wasm` run either half on its own.

## How the values are proved

The reference is the Python section builder of etere (`etere/core/properties_parts/`), which
evaluates every property in 60-digit decimal arithmetic. `scripts/gen_vectors.py` runs it at the
commit `catalogue/SOURCE.json` names and writes:

* `vectors/catalogue.json`: every catalogue section;
* `vectors/parametric.json`: a seeded set of each of the seven kinds, its lengths in mm, m or in,
  with rolled and welded I sections and rounded, sharp-cornered and built-up rectangular tubes.

Each entry is a shape, its unit and every property the reference writes, with the Timoshenko shear
areas of the reference's `timoshenko_shear.py`, as the big-endian bits
of the double; an entry the reference refuses holds its message instead. The native tests
(`crates/aether-sections/tests/golden.rs`) and the WebAssembly test (`tests/wasm.test.mjs`) build
every entry, compare every property by its bits and every refusal word for word. Each also moves
one property of one entry by one unit in the last place and asserts that the comparison reports
that property and no other, and does the same for one refusal.

`vectors/beyond.json` holds what the reference does not compute: each shape of the parametric set
through `check`, and where it passes, its fibre moment about the centroid and about a pole, its
Wagner coefficients about that pole, its outline's area and point counts, and a tube's warping
constant. This library writes it (`crates/aether-sections/tests/beyond.rs`, with
`AETHER_SECTIONS_WRITE_BEYOND=1`), so the file proves no value: it freezes them, and the WebAssembly
test holds the module to it bit for bit. What holds the values is the native tests beside it: each
kind's closed forms, the fibre moment of a circle `π R⁶ / 12`, and the outline's polygon reaching
the exact value as its chords are refined.

`scripts/gen_vectors.py` checks the copies, with the reference checkout's own Python environment:

```sh
python scripts/gen_vectors.py --etere <checkout> --commit <sha>           # exit 1 names each file that differs
python scripts/gen_vectors.py --etere <checkout> --commit <sha> --write   # regenerate catalogue/ and vectors/
```

The checkout must be at the named commit with no change under `etere/` or `registry/catalogue/`.
`.gitattributes` keeps `catalogue/` and `vectors/` byte for byte through a checkout, so the check
reads the committed bytes on every platform.

## Licence

Apache-2.0. See `LICENSE`.
