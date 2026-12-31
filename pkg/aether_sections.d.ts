/* tslint:disable */
/* eslint-disable */

/**
 * The fibre moment `I_n` of the shape `shape_json` about a pole, in mm⁶. The pole is a point from the centroid, in the
 * shape's `unit`. The shear centre is at `pole_y = -y_o`, `pole_z = -z_o`, which `section_properties` gives in mm. A
 * refusal is thrown as an `Error` that names the reason.
 */
export function fibre_moment(shape_json: string, unit: string, pole_y: number, pole_z: number): number;

/**
 * The properties of a section, as JSON text: `{"kind", "geometry_type", "properties": {name: value, ...}}`, always
 * in mm, mm², mm³, mm⁴, mm⁶ and radians. `unit`, the unit of the shape's lengths: `mm`, `cm`, `m`, `in` or `ft`.
 *
 * `shape_json`, JSON text, by kind (a radius `r` left out is 0):
 * - `{"kind": "i", h, b, t_w, t_f, r}` a doubly symmetric I
 * - `{"kind": "rect", b, h}`, `{"kind": "circle", d}` solid
 * - `{"kind": "chs", d, t}`, `{"kind": "rhs", b, h, t, r, "box"}` hollow
 * - `{"kind": "u", h, b, t_w, t_f}` a plain channel, `{"kind": "c", h, b, t, g}` a lipped one
 * - `{"kind": "l", h, b, t, r}` a plain angle
 *
 * The names of the properties: `A`, `I_y`, `I_z`, `W_el_y`, `W_el_z`, `W_pl_y`, `W_pl_z`, `I_T`, `I_w`, the shear areas
 * for stiffness `A_s_y`, `A_s_z` and for a design check `A_vy`, `A_vz`, `A_w`, and `y_o`, `z_o`, how far the shear
 * centre lies from the centroid towards -y and -z. README.md says which kind has which, and what a lipped channel
 * and an angle have in their place. A refusal is thrown as an `Error` that names the reason.
 */
export function section_properties(shape_json: string, unit: string): string;

/**
 * Whether the shape `shape_json`, its lengths in `unit`, makes a section. One that does not is thrown as an `Error`
 * that names the dimension, its lengths in mm.
 */
export function shape_check(shape_json: string, unit: string): void;

/**
 * Wagner's coefficients `[beta_y, beta_z]` of the shape `shape_json`, in mm. The shear centre is a point from the
 * centroid, in the shape's `unit`: `y0 = -y_o` and `z0 = -z_o`, which `section_properties` gives in mm. A refusal is
 * thrown as an `Error` that names the reason.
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
