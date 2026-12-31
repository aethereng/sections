# How the values are checked

Four things are checked apart from each other: that the arithmetic is right to the last bit, that both builds give the same, that the formulas
are the right ones, and how near an approximate formula is to the full theory.

## The arithmetic: a second implementation

Etere, a sister project, holds a second implementation of the same forms in Python. It evaluates them in 60-digit decimal, where this library uses
exact fractions. The two share no code. `scripts/gen_vectors.py` runs it at the commit that `catalogue/SOURCE.json` names and writes its values as
the bits of each double:

| File | What it holds |
| --- | --- |
| `vectors/catalogue.json` | every entry of the catalogue |
| `vectors/parametric.json` | 360 shapes of every kind but the angle, drawn at random from a fixed seed, in mm, m and in |

The tests build each entry and compare every property by its bits, and every refusal word for word. They also move one property by its last bit, and one word of
a refusal, and see that exactly this is reported.

Etere's repository is not public yet. The vectors are committed here, so nothing in this repository needs it but writing them anew.

## Both builds

`tests/wasm.test.mjs` runs the same vectors through the WebAssembly module. `vectors/beyond.json` adds what the reference does not compute: the check, the fibre
moment, Wagner's coefficients, the outline and 42 angles. This library writes that file itself, so it proves no value. It freezes them, and
holds the module to the native library.

`pkg/` is the built module, and it is committed. `npm run check:pkg` builds it again and compares it byte for byte. The module holds source paths written the way
the building system writes them, so this holds on the system that built it: Windows, at present.

## The formulas

| What | Held by |
| --- | --- |
| Area integrals of every kind | the drawn outline's own integrals, which reach the exact value as its arcs are refined (`tests/convergence.rs`) |
| Rolled I sections: area, `I_y` and plastic moduli | the printed tables, for an IPE 300, an HE 200 B and a W18x50, to 1.5 % or better (`src/tests/builders_and_oracles.rs`) |
| The angle: area, centroid, second moments and `alpha` | every printed digit of EN 10056-1 for six sizes, with the rounded toes taken off by their closed form; and of 45x45x5 but for two values, where the table contradicts itself (`tests/angle.rs`) |
| The angle: `I_T` | every printed digit of the torsional constant of 18 angles in British Steel's datasheets |
| Shear areas of the angle | the shear flow summed along its legs |
| Fibre moment | the closed form of a circle, $\pi R^6/12$, and sums over small rectangles |
| Wagner's coefficients | a channel worked in the literature, summed by rectangles; and the angle's mono-symmetry index in the datasheets, to 1 % |

## The approximations

A thin-walled formula takes each wall as a line, and that costs some accuracy. `scripts/continuum.py` measures it. It computes torsion, warping, the shear centre and
the shear areas on the whole cross-section by finite elements, and compares:

```sh
python scripts/continuum.py '{"kind": "i", "h": 300, "b": 150, "t_w": 7.1, "t_f": 10.7, "r": 15}'
python scripts/continuum.py --table        # the table of the theory page
python scripts/continuum.py --catalogue    # all 2,005 entries, some minutes
```

It needs numpy and scipy, and Node, through which it asks the library. In a Windows command prompt write the first line's quotes the other way round. [The theory page](theory.md#how-near-the-closed-forms-are) shows what comes out.

## The catalogue

Each `.dims.yaml` file names the document its rows were typed from, and says which rows differ from another table of the same sections and why. A test holds every
property that the `.json` files state to what this library computes from the same dimensions, bit for bit, and another builds each section in every length
unit. The files are copies of the reference's, with their SHA-256 sums in `catalogue/SOURCE.json`; [`catalogue/README.md`](../catalogue/README.md) says how to read
them.
