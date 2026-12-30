# Contributing

Corrections, new kinds of section and new families for the catalogue are welcome. For anything larger than a fix, open an issue first, so
that we agree on the formula and on its source before you write it.

## A value looks wrong

Open an issue with the shape, the unit, the value you get and the value you expect, and where the expected one comes from: the document, its
edition and its page. A table is a good start and no proof. Printed tables hold misprints, and the catalogue's own files name some.

## A section is missing or wrong in the catalogue

Open an issue with the document and the page. The catalogue is a copy: its files are written by `scripts/gen_vectors.py` from the
reference's (see [How the values are checked](docs/verification.md)), so a pull request that edits them by hand cannot be merged. We change the row in both places.

A section enters with the dimensions that its maker or its standard prints, never with the printed properties.

## A new kind of section, or a new property

1. State the formula and its source on [the theory page](docs/theory.md), and what it leaves out.
2. Write it in `Exact` ([`exact.rs`](crates/aether-sections/src/exact.rs)) and round it once, at the end. A sum of rounded values has another last digit.
3. Refuse what it cannot answer, in words that name the dimension or the ratio. A fitted formula has a range: say where it ends.
4. Test it against something that is not itself: a closed form, a printed table, or a sum over small pieces. Then add the kind to
   [`scripts/continuum.py`](scripts/continuum.py) and put a line of it in the table.
5. Write `vectors/beyond.json` again:

   ```sh
   AETHER_SECTIONS_WRITE_BEYOND=1 cargo test -p aether-sections --test beyond
   ```

## Before you open a pull request

```sh
npm run build:wasm
npm test
npm run check
```

- `pkg/` is committed with the change that moves it. It rebuilds to the same bytes on Windows only, at present. If you are on another system leave `pkg/` as
  it is and say so, and we build it.
- `npm run check:notices` fails where a dependency changed. `npm run notices` writes the file again.
- A value of the vectors that moves is a change for every user. Say in the changelog which one moves and why.
- Keep a function under 100 lines and a file under 1,000. The check refuses more.

## Sign-off and licence

Every commit carries a sign-off, which certifies the [Developer Certificate of Origin 1.1](https://developercertificate.org): that you wrote the change or
have the right to submit it.

```sh
git commit -s
```

Contributions are licensed as the repository is, under Apache-2.0. There is no separate agreement to sign.
