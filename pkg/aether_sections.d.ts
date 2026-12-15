/* tslint:disable */
/* eslint-disable */

/**
 * The fibre moment `I_n` of the shape `shape_json` about the pole `(pole_y, pole_z)` from its
 * centroid, the shape's lengths and the pole's in `unit`, in mm⁶. A refusal is thrown as an
 * `Error` carrying its words.
 */
export function fibre_moment(shape_json: string, unit: string, pole_y: number, pole_z: number): number;

/**
 * The properties of the section `shape_json` describes (`{"kind": "i", "h": ..., ...}`), its
 * lengths in `unit` (`mm`, `cm`, `m`, `in` or `ft`), as JSON:
 * `{"kind", "geometry_type", "properties": {name: value, ...}}`, the values in mm units under the
 * names the reference writes them by. A refusal is thrown as an `Error` carrying its words.
 */
export function section_properties(shape_json: string, unit: string): string;

/**
 * Whether the shape `shape_json` describes, its lengths in `unit`, makes a section. A shape that
 * does not is thrown as an `Error` carrying the words that name the dimension.
 */
export function shape_check(shape_json: string, unit: string): void;

/**
 * Wagner's coefficients `[beta_y, beta_z]` of the shape `shape_json` about the shear centre
 * `(y0, z0)` from its centroid, the shape's lengths and the shear centre's in `unit`, in mm. A
 * refusal is thrown as an `Error` carrying its words.
 */
export function wagner(shape_json: string, unit: string, y0: number, z0: number): Float64Array;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly fibre_moment: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number, number];
    readonly section_properties: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly shape_check: (a: number, b: number, c: number, d: number) => [number, number];
    readonly wagner: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number, number, number];
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
