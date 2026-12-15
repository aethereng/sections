// The WebAssembly build against the golden vectors. Every entry of vectors/catalogue.json and
// vectors/parametric.json goes through pkg/aether_sections_bg.wasm: every property the reference
// wrote is compared by its IEEE-754 bits, and every refusal word for word. Build first:
// `npm run build:wasm`.

import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { initSync, section_properties } from '../pkg/aether_sections.js'

const root = new URL('../', import.meta.url)
const read = (rel) => readFileSync(new URL(rel, root))
initSync({ module: read('pkg/aether_sections_bg.wasm') })

/** A double's IEEE-754 bits as 16 hex digits, big-endian: the vectors' form. */
function bits(x) {
  const view = new DataView(new ArrayBuffer(8))
  view.setFloat64(0, x)
  return view.getBigUint64(0).toString(16).padStart(16, '0')
}

/** The wasm's properties of one entry: shape and values cross as JSON, each double exactly. */
function computed(entry) {
  return JSON.parse(section_properties(JSON.stringify(entry.shape), entry.unit))
}

/** The words the wasm refuses an entry in, or null where it builds the entry. */
function refusal(entry) {
  try {
    computed(entry)
    return null
  } catch (err) {
    return err.message
  }
}

/**
 * Every entry against the reference's outcome: each property compared by bits, each refusal word
 * for word. Returns the mismatches as [id, property or 'refusal'], the built entries counted by
 * kind, the properties compared, the refusals compared, the built entries whose vector holds both
 * Timoshenko shear areas, and the milliseconds the wasm took.
 */
function compare(doc) {
  const bad = []
  const kinds = {}
  let compared = 0
  let refusals = 0
  let shearAreas = 0
  let ms = 0
  for (const e of doc.entries) {
    if ('refusal' in e) {
      refusals += 1
      if (refusal(e) !== e.refusal) bad.push([e.id, 'refusal'])
      continue
    }
    const t0 = performance.now()
    const out = computed(e)
    ms += performance.now() - t0
    kinds[out.kind] = (kinds[out.kind] ?? 0) + 1
    if ('A_s_y' in e.properties && 'A_s_z' in e.properties) shearAreas += 1
    for (const [name, hex] of Object.entries(e.properties)) {
      compared += 1
      if (!(name in out.properties) || bits(out.properties[name]) !== hex) bad.push([e.id, name])
    }
    // a property the wasm writes that the reference does not is a mismatch too
    for (const name of Object.keys(out.properties)) {
      if (!(name in e.properties)) bad.push([e.id, name])
    }
  }
  return { bad, kinds, compared, refusals, shearAreas, ms }
}

const vectors = (rel) => JSON.parse(read(rel).toString('utf8'))

/** `refused`: whether the vectors must hold a refusal (the parametric set) or none (the catalogue). */
function assertBitForBit(t, rel, minEntries, kindsNeeded, refused) {
  const { bad, kinds, compared, refusals, shearAreas, ms } = compare(vectors(rel))
  const entries = Object.values(kinds).reduce((a, b) => a + b, 0)
  t.diagnostic(`${rel}: ${entries} sections ${JSON.stringify(kinds)}, ${compared} properties, ` +
    `${refusals} refusals, ${bad.length} differ, ${ms.toFixed(0)} ms in the wasm`)
  assert.ok(entries + refusals >= minEntries, `precondition: ${rel} holds its sections`)
  for (const k of kindsNeeded) assert.ok(k in kinds, `precondition: ${rel} holds a ${k}`)
  assert.equal(shearAreas, entries, `precondition: every built entry of ${rel} holds A_s_y and A_s_z`)
  assert.equal(refusals > 0, refused, `precondition: ${rel} holds a refusal only where one is expected`)
  assert.deepEqual(bad.slice(0, 5), [], `${bad.length} properties differ from the reference`)
}

test('every catalogue section matches the reference bit for bit', (t) => {
  assertBitForBit(t, 'vectors/catalogue.json', 2005, ['i', 'chs', 'rhs'], false)
})

test('the parametric set of each kind matches the reference bit for bit', (t) => {
  assertBitForBit(t, 'vectors/parametric.json', 7 * 40, ['i', 'rect', 'circle', 'chs', 'rhs', 'u', 'c'], true)
})

test('the comparison sees a refusal', () => {
  const doc = vectors('vectors/parametric.json')
  const at = doc.entries.findIndex((e) => 'refusal' in e)
  const builtAt = doc.entries.findIndex((e) => !('refusal' in e))
  assert.ok(at >= 0 && builtAt >= 0, 'precondition: a refusal row and a built row')
  const words = structuredClone(doc)
  words.entries[at].refusal += ' '
  assert.deepEqual(compare(words).bad, [[doc.entries[at].id, 'refusal']])
  const built = structuredClone(doc)
  delete built.entries[builtAt].properties
  built.entries[builtAt].refusal = 'refused'
  assert.deepEqual(compare(built).bad, [[doc.entries[builtAt].id, 'refusal']])
})

test('the comparison sees one ulp', () => {
  const cases = [
    ['vectors/parametric.json', 300, 'W_pl_z'],
    ['vectors/catalogue.json', 2000, 'I_T'],
    ['vectors/parametric.json', 350, 'A_s_y'],
    ['vectors/catalogue.json', 1000, 'A_s_z'],
  ]
  for (const [rel, at, name] of cases) {
    const doc = vectors(rel)
    const props = doc.entries[at].properties
    assert.ok(name in props, `precondition: ${rel} entry ${at} holds ${name}`)
    props[name] = (BigInt(`0x${props[name]}`) + 1n).toString(16).padStart(16, '0')
    assert.deepEqual(compare(doc).bad, [[doc.entries[at].id, name]], rel)
  }
})

test('a refusal is thrown with its words', () => {
  const box = JSON.stringify({ kind: 'rhs', b: 100, h: 200, t: 10, r: 15, box: true })
  assert.throws(() => section_properties(box, 'mm'), /a box section is built up of plates and takes no corner radius r/)
  const ok = JSON.stringify({ kind: 'rhs', b: 100, h: 200, t: 10, r: 0, box: true })
  assert.equal(JSON.parse(section_properties(ok, 'mm')).kind, 'rhs')
  assert.throws(() => section_properties(ok, 'yd'), /unknown unit "yd" for a length/)
})
