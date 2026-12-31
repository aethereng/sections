// The WebAssembly build against the golden vectors. Every entry of vectors/catalogue.json and
// vectors/parametric.json goes through pkg/aether_sections_bg.wasm: every property the reference
// wrote is compared by its IEEE-754 bits, and every refusal word for word. Build first:
// `npm run build:wasm`.

import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import {
  fibre_moment,
  initSync,
  section_properties,
  shape_check,
  wagner,
} from '../pkg/aether_sections.js'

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

/** The words a call throws, or null where it returns. */
function thrown(call) {
  try {
    call()
    return null
  } catch (err) {
    return err.message
  }
}

/**
 * Every entry of vectors/beyond.json through the module: the check's words, the fibre moment about
 * the centroid and about the entry's pole, and Wagner's coefficients about the pole, each by bits;
 * and an angle's every property by its bits, or the words it is not built in. Returns the mismatches
 * as [id, property], the entries, those the check refuses, and the angles built.
 */
function compareBeyond(doc) {
  const bad = []
  let refusals = 0
  let built = 0
  for (const e of doc.entries) {
    const shape = JSON.stringify(e.shape)
    const words = thrown(() => shape_check(shape, e.unit))
    if ('check' in e) {
      refusals += 1
      if (words !== e.check) bad.push([e.id, 'check'])
      continue
    }
    if (words !== null) bad.push([e.id, 'check'])
    const [y, z] = e.pole
    if (bits(fibre_moment(shape, e.unit, 0, 0)) !== e.I_n) bad.push([e.id, 'I_n'])
    if (bits(fibre_moment(shape, e.unit, y, z)) !== e.I_n_pole) bad.push([e.id, 'I_n_pole'])
    const betas = Array.from(wagner(shape, e.unit, y, z), bits)
    if (betas.join() !== e.beta_pole.join()) bad.push([e.id, 'beta_pole'])
    if ('refusal' in e && refusal(e) !== e.refusal) bad.push([e.id, 'refusal'])
    if (!('properties' in e)) continue
    // an angle, which the reference has none of: every property the module writes
    built += 1
    const { properties } = computed(e)
    for (const name of new Set([...Object.keys(e.properties), ...Object.keys(properties)])) {
      const both = name in e.properties && name in properties
      if (!both || bits(properties[name]) !== e.properties[name]) bad.push([e.id, name])
    }
  }
  return { bad, entries: doc.entries.length, refusals, built }
}

test('every property beyond the reference matches the native library bit for bit', (t) => {
  const { bad, entries, refusals, built } = compareBeyond(vectors('vectors/beyond.json'))
  t.diagnostic(`vectors/beyond.json: ${entries} entries, ${refusals} refused, ${built} angles built, ${bad.length} differ`)
  assert.ok(entries >= 8 * 40 && refusals > 0, 'precondition: the set and a refusal in it')
  assert.equal(built, 40, 'precondition: the angles')
  assert.deepEqual(bad.slice(0, 5), [], `${bad.length} properties differ from the native library`)
})

test('the beyond comparison sees one ulp and a refusal', () => {
  const doc = vectors('vectors/beyond.json')
  const at = doc.entries.findIndex((e) => 'I_n_pole' in e)
  const refusedAt = doc.entries.findIndex((e) => 'check' in e)
  assert.ok(at >= 0 && refusedAt >= 0, 'precondition: a built row and a refused row')
  const moved = structuredClone(doc)
  moved.entries[at].I_n_pole = (BigInt(`0x${doc.entries[at].I_n_pole}`) + 1n).toString(16).padStart(16, '0')
  assert.deepEqual(compareBeyond(moved).bad, [[doc.entries[at].id, 'I_n_pole']])
  const angleAt = doc.entries.findIndex((e) => 'properties' in e)
  assert.ok(angleAt >= 0, 'precondition: an angle')
  const turned = structuredClone(doc)
  const props = turned.entries[angleAt].properties
  props.alpha = (BigInt(`0x${props.alpha}`) + 1n).toString(16).padStart(16, '0')
  assert.deepEqual(compareBeyond(turned).bad, [[doc.entries[angleAt].id, 'alpha']])
  const words = structuredClone(doc)
  words.entries[refusedAt].check += ' '
  assert.deepEqual(compareBeyond(words).bad, [[doc.entries[refusedAt].id, 'check']])
})

test('a shape whose dimensions make no section is refused by the check, and a section is not', () => {
  const rect = JSON.stringify({ kind: 'rect', b: -1, h: 0.4 })
  assert.throws(() => shape_check(rect, 'mm'), /^Error: its b is -1, and a length needs to be above 0$/)
  // the flange is narrower than the web
  const narrow = JSON.stringify({ kind: 'i', h: 0.2159, b: 0.01, t_w: 0.01016, t_f: 0.017399 })
  assert.throws(
    () => shape_check(narrow, 'mm'),
    /^Error: its web t_w plus two radii r 0\.01016 is not below its flange width b 0\.01$/,
  )
  assert.throws(() => fibre_moment(narrow, 'mm', 0, 0), /its web t_w plus two radii r/)
  assert.throws(() => wagner(rect, 'mm', 0, 0), /its b is -1/)
  const wide = JSON.stringify({ kind: 'i', h: 0.2159, b: 0.205994, t_w: 0.01016, t_f: 0.017399 })
  assert.equal(shape_check(wide, 'mm'), undefined)
  assert.equal(shape_check(JSON.stringify({ kind: 'rect', b: 1, h: 0.4 }), 'mm'), undefined)
})

test('a coordinate left out is refused, and a section takes its own shear centre with the sign turned', () => {
  const channel = JSON.stringify({ kind: 'u', h: 200, b: 80, t_w: 6, t_f: 10 })
  assert.throws(() => wagner(channel, 'mm'), /^Error: the shear centre \[NaN, NaN\] needs two finite coordinates$/)
  assert.throws(() => fibre_moment(channel, 'mm', 0), /^Error: the pole \[0, NaN\] needs two finite coordinates$/)
  // the README's example
  const { y_o } = JSON.parse(section_properties(channel, 'mm')).properties
  assert.equal(y_o, 53.00334266169154)
  assert.deepEqual([...wagner(channel, 'mm', -y_o, 0)], [211.05730710738163, 0])
})
