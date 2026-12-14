// Type declarations for @rustmotion/web and @rustmotion/web/player.

declare module "@rustmotion/web" {
  export const ABI_VERSION: 2;
  export const CACHE_VERSION: string;
  export const DEFAULT_CACHE_CAP_BYTES: number;

  export class RustMotionError extends Error {
    code: string;
    constructor(code: string, message: string);
  }

  export type Tier = "webgpu" | "webgl2" | "canvas2d";
  export type Quality = "auto" | "low" | "medium" | "high";
  export type Rgba = [number, number, number, number];

  export interface FetchPolicy {
    mode?: "same-origin" | "allowlist";
    origins?: string[];
    credentials?: RequestCredentials;
  }

  export interface TelemetryOptions {
    enabled: boolean;
    endpoint?: string;
  }

  export interface RuntimeOptions {
    canvas: HTMLCanvasElement | OffscreenCanvas;
    wasmUrl?: string;
    wasmBytes?: ArrayBuffer | Uint8Array;
    assetBaseUrl?: string;
    fetchPolicy?: FetchPolicy;
    quality?: Quality;
    captions?: boolean;
    authToken?: string;
    telemetry?: TelemetryOptions;
    onEvent?: (event: string, data: unknown) => void;
    loop?: boolean;
    deepLink?: boolean;
    debug?: boolean;
    hotReload?: boolean;
    hotReloadIntervalMs?: number;
    cacheCapBytes?: number;
    strictAssets?: boolean;
    forceTier?: Tier;
    workerUrl?: string | URL;
    moduleUrl?: string;
  }

  export interface SceneInfo {
    id: string;
    name: string;
    start_frame: number;
    duration_frames: number;
  }

  export interface AssetInfo {
    path: string;
    sha256?: string;
  }

  export interface ProjectInfo {
    ok: true;
    name: string;
    width: number;
    height: number;
    fps: number;
    duration_frames: number;
    scenes: SceneInfo[];
    assets: AssetInfo[];
    hash: string;
  }

  export type Overlay =
    | { kind: "text"; text: string; x: number; y: number; size: number; color: Rgba; align?: string }
    | { kind: "rect"; x: number; y: number; w: number; h: number; color: Rgba };

  export interface Subtitle {
    text: string;
    language: string;
  }

  export interface FrameStats {
    objects: number;
    nodes: number;
    characters: number;
    draw_calls: number;
  }

  /** Raw draw-list response from the core's evaluate command. */
  export interface FrameData {
    ok: true;
    frame: number;
    scene_index: number;
    local_frame: number;
    background: Rgba;
    view: number[];
    proj: number[];
    /** Flat world-space triangles: [x,y,z,r,g,b,a, ...] */
    vertices: number[];
    vertex_count: number;
    triangle_count: number;
    subtitle: Subtitle | null;
    overlays: Overlay[];
    stats: FrameStats;
    hash: string;
  }

  export interface Snapshot {
    dataUrl: string | null;
    stats: FrameStats | null;
    hash: string | null;
    frame: number;
    tier: Tier;
    subtitle: string | null;
  }

  export interface RuntimeState {
    ok: true;
    loaded: boolean;
    frame: number;
    parameters: Record<string, unknown>;
    name: string | null;
    duration_frames: number;
    fps: number;
    playing: boolean;
    tier: Tier;
    orbit: { yaw: number; pitch: number };
    captions: boolean;
    quality: Quality;
  }

  export interface Capabilities {
    ok: true;
    tier: Tier;
    preferredTier: Tier;
    abi: number;
    features: Record<string, boolean>;
    limits: Record<string, number>;
  }

  export interface ThreeConvertResult {
    ok: true;
    ron: string;
    report: { converted: string[]; skipped: string[] };
  }

  export interface Runtime {
    readonly canvas: HTMLCanvasElement | OffscreenCanvas;
    readonly tier: Tier;
    readonly playing: boolean;
    readonly frame: number;
    readonly project: ProjectInfo | null;
    loadProject(source: string | Record<string, unknown>): Promise<ProjectInfo>;
    play(): void;
    pause(): void;
    seek(frame: number): FrameData;
    seekSeconds(seconds: number): FrameData;
    evaluate(frame: number): FrameData;
    setParameter(name: string, value: unknown): Record<string, unknown>;
    on(event: string, callback: (data: never) => void): () => void;
    snapshot(): Promise<Snapshot>;
    getState(): RuntimeState;
    /** @deprecated Use getState() instead. */
    state(): RuntimeState;
    capabilities(): Capabilities;
    convertThreeScene(scene: Record<string, unknown>): ThreeConvertResult;
    hashBytes(bytes: Uint8Array | ArrayBuffer, sha256: string): { ok: true; match: boolean; actual: string };
    resetOrbit(): void;
    dispose(): void;
  }

  export function createRuntime(opts: RuntimeOptions): Promise<Runtime>;
  export function createWorkerRuntime(opts: RuntimeOptions): Promise<Runtime>;
  export function workerSupported(canvas: HTMLCanvasElement): boolean;
  export function workerSource(moduleUrl: string): string;
  export function runWorker(): void;

  // Pure helpers
  export function selectTierName(webgpu: boolean, webgl2: boolean): Tier;
  export function tierNameFromCode(code: number): Tier;
  export function decideFetch(
    url: string,
    policy: FetchPolicy | undefined,
    baseOrigin: string | null
  ): { allowed: boolean; code: string; origin: string | null; reason: string };
  export function cacheKey(url: string): string;
  export function planEviction(
    entries: Array<{ key: string; size: number; lastAccess: number }>,
    capBytes: number,
    incomingBytes: number
  ): { evict: string[]; fits: boolean };
  export function parseDeepLink(hash: string): { frame: number | null; scene: string | null };
  export function bytesToBase64(bytes: Uint8Array): string;
  export function multiplyMat4(a: number[], b: number[]): number[];
  export function transformPoint(m: number[], v: [number, number, number]): [number, number, number, number];
  export function applyOrbit(view: number[], yaw: number, pitch: number): number[];

  export class AssetCache {
    constructor(opts?: { capBytes?: number; useIndexedDb?: boolean });
    capBytes: number;
    get(url: string): Promise<{ key: string; bytes: ArrayBuffer; size: number; lastAccess: number; sha256: string | null } | null>;
    put(url: string, bytes: ArrayBuffer, sha256?: string): Promise<boolean>;
    clear(): Promise<void>;
  }
}

declare module "@rustmotion/web/player" {
  import type { Quality, Runtime, RuntimeOptions, Snapshot } from "@rustmotion/web";

  export interface PlayerOptions extends Omit<RuntimeOptions, "canvas"> {
    projectUrl?: string;
    project?: string | Record<string, unknown>;
    allowedOrigins?: string[];
    parentOrigin?: string;
    postFrameEvents?: boolean;
    controls?: boolean;
    width?: number;
    height?: number;
    quality?: Quality;
    captions?: boolean;
    debug?: boolean;
    deepLink?: boolean;
  }

  export interface Player {
    ready: Promise<Runtime>;
    runtime(): Runtime | null;
    element: HTMLElement;
    play(): void;
    pause(): void;
    seek(frame: number): void;
    setParameter(name: string, value: unknown): void;
    snapshot(): Promise<Snapshot>;
    dispose(): void;
  }

  export function createPlayer(container: HTMLElement, opts?: PlayerOptions): Player;
  export function validateMessageOrigin(
    origin: string,
    allowedOrigins: string[] | undefined,
    selfOrigin: string | null
  ): boolean;
  export function formatTime(seconds: number): string;
  export function embedCode(opts: {
    src: string;
    width?: number;
    height?: number;
    title?: string;
  }): string;
  export function parseDeepLink(hash: string): { frame: number | null; scene: string | null };
}
