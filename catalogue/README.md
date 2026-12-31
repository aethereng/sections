# The catalogue's files

`<family>.dims.yaml` is what was typed: the designation and the dimensions of each section as its document prints them, in the document's unit. `<family>.json` is
what was computed from it. `SOURCE.json` holds the commit that the files come from and their SHA-256 sums.

The files are copies, byte for byte, of those that Etere keeps, the design checker whose second implementation this library is held to. Some comments in them
therefore speak of Etere: "computed by etere", a folder `registry/`, a script `gen_section_catalogue.py`. None of these is in this repository. To have a
row changed, [open an issue](../CONTRIBUTING.md#a-section-is-missing-or-wrong-in-the-catalogue).

In a `.json` file each section has

| Key | What it is |
| --- | --- |
| `id`, `family`, `kind` | The designation, with `nominal wall` added where an HSS is taken on that, the family and the kind of shape |
| `wall`, `designation` | An HSS alone: `design` or `nominal`, and the designation without the addition |
| `plate_dims`, `unit` | The dimensions and their unit. A rolled I's have the names that its shape takes; an HSS's are `H`, `B`, `t` and `r`, or `D` and `t` |
| `properties` | By name, each with its `value` and the `unit` of it, always in mm. The shear areas for stiffness, `A_s_y` and `A_s_z`, are not among them |
| `source` | The document that the dimensions were typed from |
| `provenance` | The same with how a radius was taken. `computed` and `open` say that the properties are our own results, yours to use under the licence. They say nothing about the document |
| `digest` | Etere's own hash of the entry. Nothing here reads it |
