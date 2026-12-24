# aether-sections

Section properties of structural steel sections, computed from their nominal plate dimensions: a
Rust library, the same library built to WebAssembly for JavaScript, and the catalogue of rolled
sections it is held to.

Every property is evaluated in exact rational arithmetic from the binary values of the dimensions
(π taken as a 51-digit decimal) and rounded once to the nearest double. Two terms no rational holds
are taken in 256-bit fixed point before the same single rounding: the exponential sum in a solid
rectangle's torsion constant to within 2⁻²³⁸ (ζ(5) taken as a 51-digit decimal), and the square roots
of an angle's principal axes and inscribed circle to within 2⁻²⁵⁰. An angle's `alpha` is the
arctangent, by the `libm` crate at a pinned version, of two values so rounded. The result does not
depend on the order of the arithmetic or on the platform, so the native library and the WebAssembly
module return the same bits.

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
| `l` | Plain angle, its corner at the lower left | leg along z `h`, leg along y `b`, each over the corner, thickness `t`, root radius `r` (0 for a sharp root) |

An angle's toes are square. A rolled angle's are rounded, to half its root radius in the tables of
EN 10056-1. Over the 91 sizes there, this shape's area is 0.2 to 1.5 % and its second moments 0.6 to
5.2 % above the rolled angle's, the most on the smallest sizes.

Dimensions may be given in `mm`, `cm`, `m`, `in` or `ft`. Each is taken to mm by one multiplication
before the section is built.

Some dimensions are refused, with a message that says why: a rolled I whose `t_w/t_f` or `r/t_f`
lies outside the span of the catalogue's rolled I sections, over which its torsion constant is
taken (`ROLLED_I_T_W_OVER_T_F`, `ROLLED_I_R_OVER_T_F`); a box section with a corner radius; a tube
corner radius below the wall or too large to leave a flat on each wall; a lipped channel whose depth
is not above its wall; an angle whose `r/t` is above 2, the span over which its torsion constant is
taken (`ANGLE_R_OVER_T`); and an unknown unit.

## Properties

The properties are in mm units.

| Name | Unit | Property |
| --- | --- | --- |
| `A` | mm² | Area |
| `I_y`, `I_z` | mm⁴ | Second moments of area about the y (major) and z (minor) axes; an angle's, about axes along its legs `b` and `h` |
| `I_yz` | mm⁴ | Product of inertia `∫ y z dA` about those axes, below 0 |
| `I_u`, `I_v` | mm⁴ | Second moments of area about the principal axes u (major) and v (minor) |
| `alpha` | rad | The angle from y to u, and from z to v, turning y towards z: π/4 for equal legs |
| `W_el_u`, `W_el_v` | mm³ | Elastic section moduli about u and v |
| `W_el_y`, `W_el_z` | mm³ | Elastic section moduli |
| `W_pl_y`, `W_pl_z` | mm³ | Plastic section moduli |
| `I_T` | mm⁴ | St-Venant torsion constant |
| `I_w` | mm⁶ | Warping constant |
| `A_vz` | mm² | Web shear area (EN 1993-1-1 6.2.6(3), for a design check's shear resistance) |
| `A_vy` | mm² | Flange shear area (EN 1993-1-1 6.2.6(3), for a design check's shear resistance) |
| `A_w` | mm² | Web area by the overall depth |
| `y_o` | mm | Distance from the centroid to the shear centre along y, the shear centre towards −y |
| `z_o` | mm | Distance from the centroid to the shear centre along z, the shear centre towards −z |
| `A_s_y` | mm² | Timoshenko shear area for a shear force along y: a beam element's shear stiffness is `G·A_s_y` |
| `A_s_z` | mm² | Timoshenko shear area for a shear force along z: a beam element's shear stiffness is `G·A_s_z` |
| `A_s_u`, `A_s_v` | mm² | Timoshenko shear areas for a shear force along u and along v |

Each kind writes the properties it has, and every kind also writes `A_s_y` and `A_s_z`:

| Kind | Properties |
| --- | --- |
| `i` | `A`, `I_y`, `I_z`, `W_el_y`, `W_el_z`, `W_pl_y`, `W_pl_z`, `I_T`, `I_w`, `A_vz`, `A_vy`, `A_w` |
| `rect`, `circle`, `chs`, `rhs` | `A`, `I_y`, `I_z`, `W_el_y`, `W_el_z`, `W_pl_y`, `W_pl_z`, `I_T` |
| `u` | `A`, `I_y`, `I_z`, `W_el_y`, `W_el_z`, `W_pl_y`, `W_pl_z`, `I_T`, `A_vz`, `A_vy`, `I_w`, `y_o`, `A_w` |
| `c` | `A_gross`, `I_y_gross`, `I_z_gross`, `W_el_y_gross`, `I_T`, `I_w`, `y_o` |
| `l` | `A`, `I_y`, `I_z`, `I_yz`, `I_u`, `I_v`, `alpha`, `W_el_u`, `W_el_v`, `I_T`, `I_w`, `y_o`, `z_o`, `A_s_u`, `A_s_v` |

The lipped channel's area, second moments and elastic modulus are those of its gross section.

An angle is the one kind whose principal axes are not y and z. A beam element that takes two second
moments and no product of inertia takes `I_u` and `I_v`, on axes turned from the legs by `alpha`;
`I_y` and `I_z` with `I_yz` left out are another section. In Rust, `Section::on_principal_axes` gives a
section of any kind so, its shear centre included; `principal_outline`, `principal_fibre_moment` and
`principal_wagner` are the shape's calls below on those axes, and `principal_turn` the turn to them.
Of every kind but the angle they give what the calls on its own axes give, bit for bit.

* Its shear centre is the crossing of its legs' middle lines. Both lines pass through it, so on the
  centreline, where a channel's warping constant is taken, an angle does not warp and `I_w` is 0.
* Its `I_T` is `Σ l t³ / 3` over the legs `b` and `h − t` with a sharp root. With a fillet it is the
  SCI Blue Book's form for a rolled angle (Eurocode 3 UK NA notes, section 3.2.6),
  `Σ l t³ / 3 + α3·D3⁴ − 0.21·t⁴` with `α3 = 0.0768 + 0.0479·r/t` and
  `D3 = 2·(3r + 2t − √2·(2r + t))`. Against Saint-Venant's torsion solved numerically it is 0.9 to
  2.7 % high over the sizes of EN 10056-1, whose `r/t` run from 0.51 to 1.75, and 3 to 7 % high at an
  `r/t` of 2.5 to 3, past the span it is taken over.
* It has no plastic modulus and no modulus about an axis along a leg here.

A rectangle's `I_T` is Saint-Venant's series for a solid rectangle, the Wood Handbook's
`K = h b³ / φ` (FPL-GTR-282, eq. 9-11), with `b` and `h` read either way round. A circle's `I_T`
is its polar moment `π d⁴ / 32`.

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
  g − t/2; an angle's legs b − t/2 and h − t/2 from the crossing of their middle lines. A root or
  corner radius does not enter.
* An angle's four areas are each for a force along that axis alone, its bending unsymmetric. Of equal
  legs all four are 5/6·t·(b − t/2). Of unequal legs a force along u also shears the section along v,
  by a coupling term that two shear areas do not hold.
* An I's `A_s_y` is 5/6·2·b·t_f and a CHS's areas are 0.5·A. The I's along z and the RHS's equal
  Cowper's Fig. 3 (p. 339) at Poisson's ratio 0.

`crates/aether-sections/src/timoshenko.rs` gives each form. They are distinct from `A_vy` and
`A_vz`: on an I, `A_s_y` is 5/6 of `A_vy`. The reference's property bag carries no Timoshenko
shear area, so the catalogue files hold none; the vectors hold both for every section.

## A shape's check, fibre moment, Wagner coefficients and outline

Four calls each take one thing from a shape and build no section, so a rolled I outside the
catalogue's span, whose torsion constant `build` refuses, still has them. Their axes: y along the
flange width `b`, z along the depth `h`, a channel's flanges running from its web towards +y and an
angle's legs from its corner towards +y and +z. Each
formula is homogeneous in the lengths, so a shape given in any one length unit with the unit `mm`
returns its values in that unit's powers.

| Call | Unit | What it gives |
| --- | --- | --- |
| `check` | | Whether the dimensions make a section: every length above 0; a wall that leaves a void short of its opposite wall; an I's `t_w + 2r` below `b` and `2(t_f + r)` below `h`; a tube's corner radius at least its wall and short of the flat on each wall, and none on a box; a channel's web below `b` and two flanges below `h`; a lipped channel's lip longer than its wall and two lips below `h`; an angle's `t + r` below each leg. A refusal names the dimension. `build` does not call it. |
| `fibre_moment(shape, pole)` | mm⁶ | `I_n = ∫ r⁴ dA − I_p² / A` about the pole, given from the centroid, `r` the distance from the pole and `I_p = ∫ r² dA`: the stiffness of a twisted member's fibres stretching, `E I_n τ⁴ / 8` at twist rate `τ`. |
| `wagner(shape, shear_centre)` | mm | `beta_y = ∫ y (y² + z²) dA / I_z − 2 y0` and `beta_z = ∫ z (y² + z²) dA / I_y − 2 z0`, the integrals about the centroid and the shear centre `(y0, z0)` given from it. An angle's pair is the vector `J⁻¹ ∫ (y, z) (y² + z²) dA − 2 (y0, z0)`, `J` the second moments with their product, which turned onto the principal axes is this form there. |
| `outline(shape)` | mm | Closed loops about the centroid, an outer one counter-clockwise and a hole clockwise: 24 chords to a circle and 3 to a fillet or a rounded corner, each point on the true arc. |
| `rhs_warping(b, h, t)` | mm⁶ | A rectangular hollow section's warping constant from Bredt's shear flow on its sharp mid-line, `bm = b − t`, `hm = h − t`: `t bm² hm² (bm − hm)² / (24 (bm + hm))`. A corner radius does not enter. |

`fibre_moment` and `wagner` are exact: each kind is a signed sum of rectangles and quarter discs (a
root fillet, an I's or an angle's, is the r × r square less its quarter disc, and a tube's rounded
corner the same), every integral a closed form in the dimensions and the 51-digit π, and each value
rounded once. The pole and the shear centre are the caller's. Every kind but the angle is symmetric
about its y axis, so its shear centre lies on it: `z0 = 0`. The outline's polygon is for drawing and
clipping; its area and second moments differ from the shape's by the slivers between each chord and
its arc.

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
* `vectors/parametric.json`: a seeded set of each kind the reference has, which is every kind but the
  angle, its lengths in mm, m or in, with rolled and welded I sections and rounded, sharp-cornered
  and built-up rectangular tubes.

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
constant; and a set of 42 angles, each through the same calls and with every property `build` gives
it, or the words it is refused in. This library writes it (`crates/aether-sections/tests/beyond.rs`, with
`AETHER_SECTIONS_WRITE_BEYOND=1`), so the file proves no value: it freezes them, and the WebAssembly
test holds the module to it bit for bit. What holds the values is the native tests beside it: each
kind's closed forms, the fibre moment of a circle `π R⁶ / 12`, and the outline's polygon reaching
the exact value as its chords are refined.

An angle's values are held by `crates/aether-sections/tests/angle.rs`. Less its two toes, each taken
off by its closed form, it gives every digit the tables of EN 10056-1 print for the area, the
centroid, `I_y`, `I_z`, `I_u`, `I_v` and tan `alpha` of 100x100x10, 100x65x10, 100x75x10, 200x100x10,
150x90x12 and 60x40x6; and of 45x45x5 but for `I_u` and `I_v`, held to 1 %, where the table's two do
not sum to its `I_y` twice over. Its `I_T` gives every printed digit of the torsional constant of 18
angles in British Steel's datasheets, and its Wagner coefficient their mono-symmetry index to 1 %.
The shear areas are held to the shear flow summed along the legs.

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
