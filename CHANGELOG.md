# Changes

One version covers the crate, the npm package and the catalogue. From 0.2.0 on, each stands on a git tag, `v<version>`.

## 0.4.0

**Changed**

- `build`, `build_in` and `section_properties` refuse dimensions that make no section, as `check` does. Until now they gave numbers for them: a flange
  width of −150 mm gave an I with a negative area. The builder of one kind, as `build_i_section`, still takes its dimensions as they are.
- `fibre_moment` and `wagner` refuse a pole or a shear centre that is not a number. In JavaScript a coordinate left out gave NaN.
- UB 406x260x132 has a web of 13.3 mm. British Steel prints 16.3 mm, which its own mass contradicts; `catalogue/ub.dims.yaml` gives the reason.

**Fixed**

- W14X873 is built in every length unit. It sets one end of the range that a rolled I's proportions are held to, and in millimetres its ratio rounded to the
  other side of that end.

**Added**

- [The theory](docs/theory.md) of every property, with how near each thin-walled formula is to the full theory, and `scripts/continuum.py`, which measures it.

## 0.3.0

- The plain angle, `l`, with its principal axes, its shear centre and its shear areas along them.
- `on_principal_axes`, `principal_turn`, `principal_outline`, `principal_fibre_moment` and `principal_wagner`: any shape on its principal axes.
- `build_rectangle_without_torsion`, `build_circle_without_torsion`, `rectangle_torsion` and `circle_torsion`.

## 0.2.4

- `I_T` of a solid round bar.

## 0.2.3

- `I_T` of a solid rectangle.

## 0.2.2 and 0.2.1

- One version for the crates and the npm package. No value moves.

## 0.2.0

- `check`, `fibre_moment`, `wagner`, `outline` and `rhs_warping`.
- Every Timoshenko shear area comes from the energy of the shear stresses at Poisson's ratio 0. Those of the I along z, the channel, the tube, the round bar and the
  lipped channel move.
- A rolled I outside the proportions of the catalogue's is refused.
- The built WebAssembly module is committed, so that a dependency by git carries it.

## 0.1.0

- Seven kinds of section, the catalogue of 2,005 entries, and the vectors that hold both builds to the reference.
