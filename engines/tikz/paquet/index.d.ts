/** Address, response, bytes or compiled module of `manim_engine.wasm`. */
export type EngineSource = string | URL | Response | BufferSource | WebAssembly.Module | Promise<Response>;
export interface Chapter { time: number; text: string }
export interface SceneErrorDetail { message: string; /** 1-based line in the scene, 0 when unknown. */ line: number }
export interface Video { fichier: Blob; largeur: number; hauteur: number }

/**
 * `<mathix-scene>`: a Manim scene compiled and played by the reader's browser.
 * Attributes: `src`, `theme` ("light" | "dark" | "auto"), `autoplay`, `start` (seconds), `controls="none"`,
 * `transparent`, `loading="eager"`, `lang` ("en" | "fr" | "ar").
 * Events: `loadeddata`, `play`, `pause`, `timeupdate`, `ended`, `error` (CustomEvent<SceneErrorDetail>).
 */
export class MathixScene extends HTMLElement {
  static wasm: EngineSource;
  readonly ready: Promise<MathixScene>;
  source: string;
  currentTime: number;
  readonly duration: number;
  readonly paused: boolean;
  readonly ended: boolean;
  readonly chapters: Chapter[];
  play(): Promise<void>;
  pause(): void;
  reload(): Promise<MathixScene>;
  toSVG(time?: number, width?: number): Promise<string>;
  toVideo(options?: { width?: number; onprogress?: (part: number) => void }): Promise<Video>;
}
export interface MountOptions { theme?: 'light' | 'dark'; autoplay?: boolean; lang?: 'en' | 'fr' | 'ar'; start?: number; controls?: boolean; transparent?: boolean; /** Pictures the scene shows with `ImageMobject("name.webp")`: name to address. */ images?: Record<string, string>; wasm?: EngineSource }
export interface Player { lis(): void; pause(): void; va(time: number): void; readonly temps: number; readonly joue: boolean; ferme(): void }
/** Mounts a player in `element`, without the tag. */
export function mount(element: Element, code: string, options?: MountOptions): Promise<Player>;
/** One image as SVG, in a browser or in Node. By default the last one. */
export function renderSVG(code: string, options?: { time?: number; width?: number; theme?: 'light' | 'dark'; wasm?: EngineSource }): Promise<string>;
/** Removes the indentation shared by all lines. Returns the code and the number of blank lines removed before it. */
export function aligne(code: string): [string, number];
declare global { interface HTMLElementTagNameMap { 'mathix-scene': MathixScene } }
