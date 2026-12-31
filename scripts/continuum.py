"""A section's torsion constant, warping constant, shear centre and shear areas from Saint-Venant's theory on the whole cross-section,
with its fillets and rounded corners: what the closed forms of the library are compared with.

The library takes these constants on the middle lines of the walls, and the torsion constant of a rolled section from a published fit.
This script takes neither. It solves three problems of plane elasticity by finite elements of the fourth degree:

* torsion: Prandtl's stress function p with  int grad p . grad f = 2 int f,  p = 0 on the outline and constant around a hole. Then
  I_T = 2 int p, and twice the hole's area times its constant with it;
* warping: the function w with  int grad w . grad f = int (z f_y - y f_z)  for every f. The shear centre is the centre of twist, and I_w is
  the integral of w^2 about it;
* shear at Poisson's ratio 0, a force V through the shear centre: the stress is grad p with  int grad p . grad f = V int (s / I) f,
  s the distance from the neutral axis. Then A_s = V^2 / int |grad p|^2.

    python scripts/continuum.py '{"kind": "i", "h": 300, "b": 150, "t_w": 7.1, "t_f": 10.7, "r": 15}'    one shape, in mm
    python scripts/continuum.py --table                                                                    the table of docs/theory.md
    python scripts/continuum.py --catalogue                                                                every section of the catalogue

It needs numpy and scipy, and Node for the library's own values (pkg/).
"""

import argparse
import json
import subprocess
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from scipy.sparse.linalg import splu
from scipy.spatial import cKDTree

ROOT = Path(__file__).resolve().parent.parent
DEGREE = 4

# ---- the mesh: blocks of a unit square, each mapped onto a part of the section ----


def graded(n_layers=4, ratio=0.3):
    """The ends of the elements along a block's side, from 0 to 1 and finer towards both: a re-entrant corner stands at an end."""
    half = [0.5 * ratio**k for k in range(n_layers - 1, -1, -1)]
    left = [0.0, *half]
    return np.array(left + [1.0 - x for x in reversed(left[:-1])])


def block(x, y, along=None):
    """The elements of one block, 25 nodes each: ``x(s, t)`` and ``y(s, t)`` map the unit square onto it."""
    ends = graded() if along is None else along
    inner = np.linspace(0.0, 1.0, DEGREE + 1)
    out = []
    for s0, s1 in zip(ends, ends[1:]):
        for t0, t1 in zip(ends, ends[1:]):
            s, t = np.meshgrid(s0 + inner * (s1 - s0), t0 + inner * (t1 - t0), indexing="ij")
            out.append(np.stack([x(s, t).ravel(), y(s, t).ravel()], axis=1))
    return out


def rectangle(x0, x1, y0, y1):
    return block(lambda s, t: x0 + s * (x1 - x0), lambda s, t: y0 + t * (y1 - y0))


def fillet(cx, cy, dx, dy, r):
    """The root fillet at the corner (cx, cy) that opens towards (dx, dy): rays from the corner to the arc."""
    arc_x = lambda t: r * (1.0 - np.cos(t * np.pi / 2))
    arc_y = lambda t: r * (1.0 - np.sin(t * np.pi / 2))
    return block(lambda s, t: cx + dx * s * arc_x(t), lambda s, t: cy + dy * s * arc_y(t))


def corner(cx, cy, dx, dy, r_in, r_out):
    """A tube's rounded corner about the centre (cx, cy), towards (dx, dy)."""
    radius = lambda s: r_in + s * (r_out - r_in)
    return block(lambda s, t: cx + dx * radius(s) * np.cos(t * np.pi / 2), lambda s, t: cy + dy * radius(s) * np.sin(t * np.pi / 2))


def grid(xs, ys, solid):
    """Rectangles between the lines ``xs`` and ``ys`` where ``solid(x, y)`` holds at the middle, a line stated twice once."""
    xs, ys = sorted(set(xs)), sorted(set(ys))
    out = []
    for x0, x1 in zip(xs, xs[1:]):
        for y0, y1 in zip(ys, ys[1:]):
            if solid((x0 + x1) / 2, (y0 + y1) / 2):
                out += rectangle(x0, x1, y0, y1)
    return out


def elements(shape):
    """The elements of a shape (mm), y along its width and z along its depth, from any origin."""
    k = shape["kind"]
    if k == "rect":
        return grid([0, shape["b"]], [0, shape["h"]], lambda x, y: True)
    if k == "i":
        h, b, tw, tf, r = (shape.get(n, 0.0) for n in ("h", "b", "t_w", "t_f", "r"))
        xs = [-b / 2, -tw / 2, tw / 2, b / 2] + ([-tw / 2 - r, tw / 2 + r] if r else [])
        ys = [-h / 2, -h / 2 + tf, h / 2 - tf, h / 2] + ([-h / 2 + tf + r, h / 2 - tf - r] if r else [])
        out = grid(xs, ys, lambda x, y: abs(y) > h / 2 - tf or abs(x) < tw / 2)
        if r:
            for sx in (-1, 1):
                for sy in (-1, 1):
                    out += fillet(sx * tw / 2, sy * (h / 2 - tf), sx, -sy, r)
        return out
    if k == "u":
        h, b, tw, tf = (shape[n] for n in ("h", "b", "t_w", "t_f"))
        return grid([0, tw, b], [-h / 2, -h / 2 + tf, h / 2 - tf, h / 2], lambda x, y: x < tw or abs(y) > h / 2 - tf)
    if k == "c":
        h, b, t, g = (shape[n] for n in ("h", "b", "t", "g"))
        xs, ys = [0, t, b - t, b], [-h / 2, -h / 2 + t, -h / 2 + g, h / 2 - g, h / 2 - t, h / 2]
        return grid(xs, ys, lambda x, y: x < t or abs(y) > h / 2 - t or (x > b - t and abs(y) > h / 2 - g))
    if k == "l":
        h, b, t, r = (shape.get(n, 0.0) for n in ("h", "b", "t", "r"))
        xs, ys = [0, t, b] + ([t + r] if r else []), [0, t, h] + ([t + r] if r else [])
        return grid(xs, ys, lambda x, y: x < t or y < t) + (fillet(t, t, 1, 1, r) if r else [])
    if k == "rhs":
        h, b, t, r = (shape.get(n, 0.0) for n in ("h", "b", "t", "r"))
        if not r:
            return grid([-b / 2, -b / 2 + t, b / 2 - t, b / 2], [-h / 2, -h / 2 + t, h / 2 - t, h / 2],
                        lambda x, y: abs(x) > b / 2 - t or abs(y) > h / 2 - t)
        fx, fy, out = b / 2 - r, h / 2 - r, []
        for s in (-1, 1):
            out += rectangle(-fx, fx, s * h / 2 if s < 0 else h / 2 - t, -h / 2 + t if s < 0 else h / 2)
            out += rectangle(s * b / 2 if s < 0 else b / 2 - t, -b / 2 + t if s < 0 else b / 2, -fy, fy)
            for q in (-1, 1):
                out += corner(s * fx, q * fy, s, q, r - t, r)
        return out
    if k == "chs":
        d, t = shape["d"], shape["t"]
        return [e for s in (-1, 1) for q in (-1, 1) for e in corner(0, 0, s, q, d / 2 - t, d / 2)]
    raise SystemExit(f"no mesh for a {k}")


# ---- the elements: Lagrange polynomials of the fourth degree on evenly spaced nodes ----


def line_basis():
    """The 5 basis functions of a line and their derivatives at its Gauss points, and the weights."""
    nodes = np.linspace(0.0, 1.0, DEGREE + 1)
    points, weights = np.polynomial.legendre.leggauss(DEGREE + 3)
    points, weights = (points + 1) / 2, weights / 2
    value, slope = np.zeros((len(points), DEGREE + 1)), np.zeros((len(points), DEGREE + 1))
    for i in range(DEGREE + 1):
        others = np.delete(nodes, i)
        p = np.poly1d(others, r=True) / np.prod(nodes[i] - others)
        value[:, i], slope[:, i] = p(points), p.deriv()(points)
    return value, slope, weights


VALUE, SLOPE, WEIGHT = line_basis()
# the 25 of a square: the products of two lines'
N, NS, NT = (np.einsum("ai,bj->abij", a, b).reshape(len(WEIGHT) ** 2, -1) for a, b in ((VALUE, VALUE), (SLOPE, VALUE), (VALUE, SLOPE)))
W = np.outer(WEIGHT, WEIGHT).ravel()


def joined(els):
    """The number of each element's nodes, those of two elements at one place the same, and how many there are."""
    points = els.reshape(-1, 2)
    near = 1e-9 * np.ptp(points, axis=0).max()
    pairs = cKDTree(points).query_pairs(near, output_type="ndarray")
    links = coo_matrix((np.ones(len(pairs)), pairs.T), shape=(len(points), len(points)))
    count, number = connected_components(links, directed=False)
    return number.reshape(els.shape[:2]), count


def loops(number, count):
    """The edges of each closed line that bounds the section, 5 nodes each. An edge of one element alone lies on it."""
    grid = np.arange((DEGREE + 1) ** 2).reshape(DEGREE + 1, -1)
    edges = np.concatenate([number[:, side] for side in (grid[0], grid[-1], grid[:, 0], grid[:, -1])])
    middle, times = np.unique(edges[:, DEGREE // 2], return_counts=True)
    alone = edges[np.isin(edges[:, DEGREE // 2], middle[times == 1])]
    links = coo_matrix((np.ones(alone.size - len(alone)), (alone[:, :-1].ravel(), alone[:, 1:].ravel())), shape=(count, count))
    of = connected_components(links, directed=False)[1]
    line = of[alone[:, 0]]
    return [alone[line == k] for k in np.unique(line)]


def torsion(k, ones, number, place, count):
    """I_T by Prandtl's stress function: ``k`` the stiffness of the Laplacian, ``ones`` the integral of each basis function."""
    lines = sorted(loops(number, count), key=lambda line: -np.ptp(place[line].reshape(-1, 2), axis=0).max())
    if len(lines) > 2:
        raise SystemExit(f"the mesh has {len(lines)} boundary lines, so two elements are not joined")
    unknown = np.full(count, -2)
    unknown[lines[0]] = -1
    load = 2.0 * ones
    if len(lines) == 2:
        # the nodes around the hole hold one value, and the hole carries it over its whole area
        unknown[lines[1]] = 0
    inside = unknown == -2
    first = len(lines) - 1
    unknown[inside] = first + np.arange(inside.sum())
    kept = unknown >= 0
    t = coo_matrix((np.ones(kept.sum()), (np.flatnonzero(kept), unknown[kept])), shape=(count, first + inside.sum())).tocsc()
    f = t.T @ load
    if first:
        f[0] += 2.0 * enclosed(place[lines[1]])
    return f @ splu((t.T @ k @ t).tocsc()).solve(f)


def enclosed(edges):
    """The area inside a tube's inner line, of the edges' own nodes, summed as sectors about its centre."""
    from_centre = edges - edges.reshape(-1, 2).mean(axis=0)
    at, along = np.einsum("gi,eic->egc", VALUE, from_centre), np.einsum("gi,eic->egc", SLOPE, from_centre)
    sector = (at[..., 0] * along[..., 1] - at[..., 1] * along[..., 0]) @ WEIGHT / 2
    return np.abs(sector).sum()


def constants(shape):
    """The constants of a shape (mm) by finite elements, by the library's names."""
    els = np.array(elements(shape))  # element, node, (y, z)
    number, count = joined(els)

    # the map's Jacobian at each Gauss point, its determinant made positive: a block may be mirrored
    ds, dt = np.einsum("gi,eic->egc", NS, els), np.einsum("gi,eic->egc", NT, els)
    det = ds[..., 0] * dt[..., 1] - ds[..., 1] * dt[..., 0]
    gy = (dt[..., 1, None] * NS - ds[..., 1, None] * NT) / det[..., None]
    gz = (ds[..., 0, None] * NT - dt[..., 0, None] * NS) / det[..., None]
    dA = np.abs(det) * W
    y, z = np.einsum("gi,eic->egc", N, els).transpose(2, 0, 1)
    area = dA.sum()
    y, z = y - (y * dA).sum() / area, z - (z * dA).sum() / area
    i_z, i_y, i_yz = (y * y * dA).sum(), (z * z * dA).sum(), (y * z * dA).sum()

    local = np.einsum("eg,egi,egj->eij", dA, gy, gy) + np.einsum("eg,egi,egj->eij", dA, gz, gz)
    rows, cols = np.repeat(number, number.shape[1], axis=1).ravel(), np.tile(number, (1, number.shape[1])).ravel()
    k = coo_matrix((local.ravel(), (rows, cols)), shape=(count, count)).tocsc()
    solver = splu(k[1:, 1:])  # the first node held: a constant moves neither stress

    def load(per_element):
        f = np.zeros(count)
        np.add.at(f, number, per_element)
        return f

    def solve(f):
        return np.concatenate([[0.0], solver.solve(f[1:])])

    twist = solve(load(np.einsum("eg,egi->ei", dA * z, gy) - np.einsum("eg,egi->ei", dA * y, gz)))
    place = np.zeros((count, 2))
    place[number.ravel()] = els.reshape(-1, 2)
    ones = load(np.einsum("eg,gi->ei", dA, N))
    out = {"A": area, "I_y": i_y, "I_z": i_z, "I_T": torsion(k, ones, number, place, count)}

    # the warping about the centre of twist holds no part that varies as 1, y or z
    w = np.einsum("gi,ei->eg", N, twist[number])
    of = lambda a, b: (a * b * dA).sum()
    w = w - of(w, np.ones_like(w)) / area
    m_y, m_z = of(w, y), of(w, z)
    d = i_y * i_z - i_yz * i_yz
    c_y, c_z = (m_y * i_y - m_z * i_yz) / d, (m_z * i_z - m_y * i_yz) / d
    out["centre"] = (-c_z, c_y)
    out["I_w"] = of(w, w) - c_y * m_y - c_z * m_z

    def shear_area(direction):
        """For a unit force along ``direction``, its bending unsymmetric where the axes are not principal."""
        qy, qz = direction
        by, bz = (qy * i_y - qz * i_yz) / d, (qz * i_z - qy * i_yz) / d
        f = load(np.einsum("eg,gi->ei", dA * (by * y + bz * z), N))
        return 1.0 / (f @ solve(f))

    out["A_s_y"], out["A_s_z"] = shear_area((1.0, 0.0)), shear_area((0.0, 1.0))
    if shape["kind"] == "l":
        alpha = 0.5 * np.arctan2(-2 * i_yz, i_y - i_z)
        out["A_s_u"] = shear_area((np.cos(alpha), np.sin(alpha)))
        out["A_s_v"] = shear_area((-np.sin(alpha), np.cos(alpha)))
    return out


# ---- beside the library ----

def library(shapes, unit="mm"):
    """The library's own values, by the built module."""
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "shapes.json"
        path.write_text(json.dumps([{"shape": s, "unit": unit} for s in shapes]), encoding="utf-8")
        run = subprocess.run(["node", "scripts/library-values.mjs", str(path)], capture_output=True, text=True, cwd=ROOT, check=True)
    return json.loads(run.stdout)


def beside(shape, own):
    """Each constant of the library over the finite elements' less one, in percent."""
    fe = constants(shape)
    out = {}
    for name in ("A", "I_y", "I_z", "I_T", "I_w", "A_s_y", "A_s_z", "A_s_u", "A_s_v"):
        if own.get(name) and fe.get(name):
            out[name] = 100 * (own[name] / fe[name] - 1)
    if "y_o" in own:
        # the library's offset is from its own centroid; both are towards -y
        out["y_o"] = 100 * (own["y_o"] / -fe["centre"][0] - 1)
    if "z_o" in own:
        out["z_o"] = 100 * (own["z_o"] / -fe["centre"][1] - 1)
    return out


TABLE = [
    ("IPE 300", {"kind": "i", "h": 300, "b": 150, "t_w": 7.1, "t_f": 10.7, "r": 15}),
    ("HE 300 B", {"kind": "i", "h": 300, "b": 300, "t_w": 11, "t_f": 19, "r": 27}),
    ("HE 300 M", {"kind": "i", "h": 340, "b": 310, "t_w": 21, "t_f": 39, "r": 27}),
    ("Welded I 800x300x10x20", {"kind": "i", "h": 800, "b": 300, "t_w": 10, "t_f": 20, "r": 0}),
    ("Channel 200x80x6x10", {"kind": "u", "h": 200, "b": 80, "t_w": 6, "t_f": 10}),
    ("Channel 200x75x8.5x11.5", {"kind": "u", "h": 200, "b": 75, "t_w": 8.5, "t_f": 11.5}),
    ("Channel 100x50x10x20", {"kind": "u", "h": 100, "b": 50, "t_w": 10, "t_f": 20}),
    ("Lipped channel 200x65x2x20", {"kind": "c", "h": 200, "b": 65, "t": 2, "g": 20}),
    ("RHS 200x100x5", {"kind": "rhs", "b": 100, "h": 200, "t": 5, "r": 7.5}),
    ("SHS 100x100x10", {"kind": "rhs", "b": 100, "h": 100, "t": 10, "r": 15}),
    ("Box 600x400x20", {"kind": "rhs", "b": 400, "h": 600, "t": 20, "r": 0, "box": True}),
    ("CHS 168.3x8", {"kind": "chs", "d": 168.3, "t": 8}),
    ("CHS 60.3x10", {"kind": "chs", "d": 60.3, "t": 10}),
    ("Rectangle 100x200", {"kind": "rect", "b": 100, "h": 200}),
    ("Angle 100x100x10", {"kind": "l", "h": 100, "b": 100, "t": 10, "r": 12}),
    ("Angle 200x100x12", {"kind": "l", "h": 200, "b": 100, "t": 12, "r": 15}),
    ("Angle 50x50x15", {"kind": "l", "h": 50, "b": 50, "t": 15, "r": 0}),
]
SHOWN = ("I_T", "I_w", "y_o", "z_o", "A_s_y", "A_s_z", "A_s_u", "A_s_v")


def table():
    own = library([s for _, s in TABLE])
    print("| Section | " + " | ".join(SHOWN) + " |")
    print("| --- |" + " --- |" * len(SHOWN))
    for (name, shape), o in zip(TABLE, own):
        d = beside(shape, o)
        print(f"| {name} | " + " | ".join(f"{d[k]:+.1f}" if k in d else "" for k in SHOWN) + " |")


# the catalogue's names for a tube's sizes, and its units
NAMES = {"D": "d", "B": "b", "H": "h"}
MM = {"mm": 1.0, "in": 25.4}


def catalogue():
    """The least, the middle and the greatest difference of each constant over each family of the catalogue."""
    for path in sorted((ROOT / "catalogue").glob("*.json")):
        if path.name == "SOURCE.json":
            continue
        rows = json.loads(path.read_text(encoding="utf-8"))["sections"]
        shapes = [{"kind": r["kind"], **{NAMES.get(k, k): v for k, v in r["plate_dims"].items()}} for r in rows]
        in_mm = [{k: v if k == "kind" else v * MM[r["unit"]] for k, v in s.items()} for s, r in zip(shapes, rows)]
        with ProcessPoolExecutor(6) as pool:
            found = list(pool.map(beside, in_mm, library(shapes, rows[0]["unit"]), chunksize=16))
        print(path.stem, len(shapes))
        for k in SHOWN:
            of = sorted((d[k], r["id"]) for d, r in zip(found, rows) if k in d)
            if of:
                print(f"  {k:6} {of[0][0]:+6.2f} ({of[0][1]})  {of[len(of) // 2][0]:+6.2f}  {of[-1][0]:+6.2f} ({of[-1][1]})")


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("shape", nargs="?", help="a shape in JSON, its lengths in mm")
    args.add_argument("--table", action="store_true")
    args.add_argument("--catalogue", action="store_true")
    a = args.parse_args()
    if a.table:
        table()
    elif a.catalogue:
        catalogue()
    elif a.shape:
        shape = json.loads(a.shape)
        for k, v in constants(shape).items():
            print(k, v)
        print({k: round(v, 3) for k, v in beside(shape, library([shape])[0]).items()}, "percent above")
    else:
        args.print_help()
        sys.exit(2)
