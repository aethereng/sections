// The library's values for the shapes of a JSON file, [{ shape, unit }, ...], for scripts/continuum.py: what
// section_properties gives for each, or { refused }.
import { readFileSync } from 'node:fs'
import { initSync, section_properties } from '../pkg/aether_sections.js'

initSync({ module: readFileSync(new URL('../pkg/aether_sections_bg.wasm', import.meta.url)) })
const values = JSON.parse(readFileSync(process.argv[2], 'utf8')).map(({ shape, unit }) => {
  try {
    return JSON.parse(section_properties(JSON.stringify(shape), unit)).properties
  } catch (error) {
    return { refused: error.message }
  }
})
console.log(JSON.stringify(values))
