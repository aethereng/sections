# SPDX-License-Identifier: Apache-2.0
"""Write the catalogue copy and the golden vectors from an etere checkout at a named commit.

The section builders of etere (`etere/core/properties_parts/`) are the reference this package is
held to. This script, run with that checkout's own Python environment, writes:

    catalogue/<family>.json, catalogue/<family>.dims.yaml   etere's registry/catalogue/ files,
                                                            byte for byte, as the commit holds them
    catalogue/SOURCE.json     the etere commit and the sha256 of each copied file
    vectors/catalogue.json    every catalogue section, built by the reference builder
    vectors/parametric.json   a seeded set of each of its seven kinds, built by the reference builder

A vector entry is the shape in this package's vocabulary, the unit its lengths are in, and every
property the reference builder writes (its aliases left out), then a rectangle's or a circle's
torsion constant I_T (`properties_parts/solid.py`'s `torsion_constant_rectangle` and
`torsion_constant_circle`) and the Timoshenko shear areas A_s_y and A_s_z
(`properties_parts/timoshenko_shear.py`), which no property bag of the reference carries, as the big-endian IEEE-754 bits of the double; where the reference refuses the shape (a
`ValueError`), the entry holds its words as `refusal` in place of the properties.
`crates/aether-sections/tests/golden.rs` builds each entry
and compares every property bit for bit, and each refusal word for word; `tests/wasm.test.mjs`
does the same through the WebAssembly build.

    python scripts/gen_vectors.py --etere <checkout> --commit <sha>           check: exit 1 names what moved
    python scripts/gen_vectors.py --etere <checkout> --commit <sha> --write   regenerate

The checkout must be at the named commit with no change under etere/ or registry/catalogue/:
the builders run from its working tree and the catalogue is read from the commit itself.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import platform
import random
import struct
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FORMAT = "aether-sections.golden/1"
SEED = 20261214
PER_KIND = 40


def git(etere: Path, *args: str) -> bytes:
    """The output of git run in the etere checkout."""
    return subprocess.run(["git", "-C", str(etere), *args], check=True, capture_output=True).stdout


def hexbits(x: float) -> str:
    """The double's big-endian IEEE-754 bits, as 16 hex digits."""
    return struct.pack(">d", float(x)).hex()


def reference_builders():
    """The reference's builder for each kind, called on a shape in this package's names."""
    from etere.core import properties as p

    return {
        "i": lambda s, u: p.build_I_section("v", s["h"], s["b"], s["t_w"], s["t_f"], "v", unit=u, r=s["r"]),
        "rect": lambda s, u: p.build_rectangle("v", s["b"], s["h"], "v", unit=u),
        "circle": lambda s, u: p.build_circle_section("v", s["d"], "v", unit=u),
        "chs": lambda s, u: p.build_CHS_section("v", s["d"], s["t"], "v", unit=u),
        "rhs": lambda s, u: p.build_RHS_section("v", s["b"], s["h"], s["t"], "v", unit=u,
                                                box=s.get("box", False), r=s["r"]),
        "u": lambda s, u: p.build_channel_section("v", s["h"], s["b"], s["t_w"], s["t_f"], "v", unit=u),
        "c": lambda s, u: p.build_cold_formed_c_section("v", s["h"], s["b"], s["t"], s["g"], "v", unit=u),
    }, p._UNITS


def properties(shape: dict, unit: str) -> dict[str, str]:
    """Every property the reference writes for `shape`, aliases left out, as hex bits, in its order,
    then a solid's torsion constant and its Timoshenko shear areas."""
    builders, units = reference_builders()
    sec = builders[shape["kind"]](shape, unit)
    out = {}
    for name, q in sec.properties.items():
        if name in sec.alias_keys:
            continue
        unit_of = units[name] if name in units else "mm^2"  # A_w, the one key the table leaves out
        assert name in units or name == "A_w", name
        out[name] = hexbits(q.to(unit_of))
    return out | solid_torsion(shape, unit) | shear_areas(shape, unit)


def solid_torsion(shape: dict, unit: str) -> dict[str, str]:
    """A rectangle's or a circle's torsion constant as the reference gives it beside its bag, as hex
    bits, on its lengths taken to mm one by one; nothing for any other kind."""
    from etere.core import properties as p
    from etere.units import length_to_mm

    if shape["kind"] == "rect":
        b, h = length_to_mm(shape["b"], unit), length_to_mm(shape["h"], unit)
        return {"I_T": hexbits(p.torsion_constant_rectangle(b, h))}
    if shape["kind"] == "circle":
        return {"I_T": hexbits(p.torsion_constant_circle(length_to_mm(shape["d"], unit)))}
    return {}


def shear_areas(shape: dict, unit: str) -> dict[str, str]:
    """The reference's Timoshenko shear areas of `shape`, as hex bits, on its lengths taken to mm
    one by one as the reference builders take them (`etere.units.length_to_mm`)."""
    from etere.core import properties as p
    from etere.units import length_to_mm

    mm = {k: length_to_mm(v, unit) for k, v in shape.items() if k not in ("kind", "box")}
    a_s = {
        "i": lambda: p.timoshenko_shear_i(mm["h"], mm["b"], mm["t_w"], mm["t_f"]),
        "u": lambda: p.timoshenko_shear_channel(mm["h"], mm["b"], mm["t_w"], mm["t_f"]),
        "rect": lambda: p.timoshenko_shear_rectangle(mm["b"], mm["h"]),
        "circle": lambda: p.timoshenko_shear_circle(mm["d"]),
        "chs": lambda: p.timoshenko_shear_chs(mm["d"], mm["t"]),
        "rhs": lambda: p.timoshenko_shear_rhs(mm["b"], mm["h"], mm["t"]),
        "c": lambda: p.timoshenko_shear_cold_formed_c(mm["h"], mm["b"], mm["t"], mm["g"]),
    }[shape["kind"]]()
    return {"A_s_y": hexbits(a_s[0]), "A_s_z": hexbits(a_s[1])}


def outcome(shape: dict, unit: str) -> dict:
    """The reference's outcome for `shape`: its properties, or the words it refuses the shape in."""
    try:
        return {"properties": properties(shape, unit)}
    except ValueError as refused:
        return {"refusal": str(refused)}


def catalogue_shape(entry: dict) -> dict:
    """A catalogue entry's plate dims in this package's vocabulary."""
    d, kind = entry["plate_dims"], entry["kind"]
    if kind == "i":
        return {"kind": "i", "h": d["h"], "b": d["b"], "t_w": d["t_w"], "t_f": d["t_f"], "r": d.get("r", 0.0)}
    if kind == "chs":
        return {"kind": "chs", "d": d["D"], "t": d["t"]}
    if kind == "rhs":
        return {"kind": "rhs", "b": d["B"], "h": d["H"], "t": d["t"], "r": d.get("r", 0.0)}
    raise ValueError(f"no shape for catalogue kind {kind!r}")


def styled(rng: random.Random, lo: float, hi: float, style: str) -> float:
    """A length drawn in [lo, hi] mm, written as the style writes it: whole, one or two decimals of
    a mm, or a converted unit's own decimals (the caller states the unit)."""
    x = rng.uniform(lo, hi)
    if style == "whole":
        return float(round(x))
    if style == "tenth":
        return round(x, 1)
    if style == "hundredth":
        return round(x, 2)
    if style == "in":
        return round(x / 25.4, 3)
    return round(x / 1000.0, 4)  # "m"


STYLES = (("whole", "mm"), ("tenth", "mm"), ("hundredth", "mm"), ("in", "in"), ("m", "m"))


def draw(rng: random.Random, kind: str, style: str) -> dict:
    """One shape of `kind` whose plates the reference builds, its lengths in `style`, drawn again
    until its plates fit together and every length but a radius is above zero."""
    L = lambda lo, hi: styled(rng, lo, hi, style)  # noqa: E731
    while True:
        if kind in ("i", "i-welded"):
            s = {"kind": "i", "h": L(100, 1000), "b": L(50, 400), "t_w": L(3, 25), "t_f": L(5, 40),
                 "r": 0.0 if kind == "i-welded" else L(5, 30)}
            # both flanges and their root radii fit in the depth; the flange is wider than the web
            ok = s["h"] > 2 * (s["t_f"] + s["r"]) and s["b"] > s["t_w"]
        elif kind == "rect":
            s, ok = {"kind": "rect", "b": L(10, 500), "h": L(10, 500)}, True
        elif kind == "circle":
            s, ok = {"kind": "circle", "d": L(10, 500)}, True
        elif kind == "chs":
            s = {"kind": "chs", "d": L(20, 1000), "t": L(1, 50)}
            ok = s["d"] > 2 * s["t"]  # the wall leaves a bore
        elif kind in ("rhs", "rhs-box"):
            s = {"kind": "rhs", "b": L(20, 600), "h": L(20, 600), "t": L(1, 30), "r": 0.0}
            if kind == "rhs-box":
                s["box"] = True
            elif rng.random() < 0.8:
                # four tubes in five take an outside corner radius of 1 to 3 walls
                s["r"] = round(s["t"] * rng.choice((1.0, 1.5, 2.0, 2.5, 3.0)), 6)
            # the walls leave a void, and the corners leave a flat on each wall
            ok = min(s["b"], s["h"]) > 2 * s["t"] and 2 * s["r"] < min(s["b"], s["h"])
        elif kind == "u":
            s = {"kind": "u", "h": L(50, 400), "b": L(30, 120), "t_w": L(4, 15), "t_f": L(6, 20)}
            # both flanges fit in the depth; the flange is wider than the web
            ok = s["h"] > 2 * s["t_f"] and s["b"] > s["t_w"]
        else:  # "c"
            s = {"kind": "c", "h": L(50, 400), "b": L(30, 120), "t": L(1, 4), "g": L(10, 40)}
            # the lips are longer than the wall is thick and do not meet, and the flanges leave a gap
            ok = s["h"] > 2 * s["g"] and s["b"] > 2 * s["t"] and s["g"] > s["t"]
        if ok and all(v > 0 for k, v in s.items() if k not in ("kind", "r", "box")):
            return s


def parametric() -> list[dict]:
    """The seeded set: PER_KIND shapes of each of the nine variants below, the n-th of each written
    in the n-th style of STYLES, cycling, and the reference's outcome for each."""
    rng = random.Random(SEED)
    kinds = ("i", "i-welded", "rect", "circle", "chs", "rhs", "rhs-box", "u", "c")
    out = []
    for kind in kinds:
        for n in range(PER_KIND):
            style, unit = STYLES[n % len(STYLES)]
            shape = draw(rng, kind, style)
            out.append({"id": f"{kind}-{n:02d}", "unit": unit, "shape": shape, **outcome(shape, unit)})
    return out


def catalogue_files(etere: Path, commit: str) -> dict[str, bytes]:
    """Each `.json` and `.dims.yaml` file of registry/catalogue/ by name, its bytes as `commit`
    holds them."""
    names = git(etere, "ls-tree", "--name-only", commit, "registry/catalogue/").decode().split()
    keep = [n for n in names if n.endswith(".json") or n.endswith(".dims.yaml")]
    return {Path(n).name: git(etere, "show", f"{commit}:{n}") for n in keep}


def catalogue_vectors(files: dict[str, bytes]) -> list[dict]:
    """The reference's outcome for every section of every family file, by file name, then in the
    file's order."""
    out = []
    for name in sorted(n for n in files if n.endswith(".json")):
        for e in json.loads(files[name])["sections"]:
            shape = catalogue_shape(e)
            out.append({"id": e["id"], "family": e["family"], "unit": e["unit"], "shape": shape,
                        **outcome(shape, e["unit"])})
    return out


def render(header: dict, entries: list[dict]) -> bytes:
    """The header's keys, then the entries one to a line, so a diff names the section that moved."""
    head = json.dumps(header, indent=1)[:-2]
    lines = ",\n".join("  " + json.dumps(e, separators=(",", ":")) for e in entries)
    return f'{head},\n "entries": [\n{lines}\n ]\n}}\n'.encode()


def build(etere: Path, commit: str) -> dict[Path, bytes]:
    """Every file this script writes, by path, with the bytes the reference at `commit` gives."""
    files = catalogue_files(etere, commit)
    header = {"format": FORMAT, "reference": "etere", "etere_commit": commit,
              "python": platform.python_version()}
    out = {ROOT / "catalogue" / n: b for n, b in files.items()}
    manifest = {"etere_commit": commit, "from": "registry/catalogue/",
                "files": {n: hashlib.sha256(b).hexdigest() for n, b in sorted(files.items())}}
    out[ROOT / "catalogue" / "SOURCE.json"] = (json.dumps(manifest, indent=1) + "\n").encode()
    out[ROOT / "vectors" / "catalogue.json"] = render(header, catalogue_vectors(files))
    out[ROOT / "vectors" / "parametric.json"] = render(header, parametric())
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--etere", required=True, type=Path)
    ap.add_argument("--commit", required=True)
    ap.add_argument("--write", action="store_true")
    a = ap.parse_args()
    commit = git(a.etere, "rev-parse", a.commit).decode().strip()
    head = git(a.etere, "rev-parse", "HEAD").decode().strip()
    dirty = git(a.etere, "status", "--porcelain", "--", "etere", "registry/catalogue").decode().strip()
    if head != commit or dirty:
        print(f"the checkout must be at {commit} with etere/ and registry/catalogue/ unchanged "
              f"(HEAD {head}; changed: {dirty or 'none'})", file=sys.stderr)
        return 3
    sys.path.insert(0, str(a.etere.resolve()))
    out = build(a.etere, commit)
    moved = [p for p, b in out.items() if not p.exists() or p.read_bytes() != b]
    if a.write:
        for p in moved:
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_bytes(out[p])
        print(f"wrote {len(moved)} of {len(out)} files")
        return 0
    for p in moved:
        print(f"differs from the reference at {commit[:12]}: {p.relative_to(ROOT)}")
    print(f"{len(out) - len(moved)} of {len(out)} files match")
    return 1 if moved else 0


if __name__ == "__main__":
    sys.exit(main())
