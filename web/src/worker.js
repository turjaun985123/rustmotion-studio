// Module worker entry for OffscreenCanvas rendering.
// Usage: createWorkerRuntime({ canvas, wasmUrl, workerUrl: new URL("./worker.js", import.meta.url) })
// Without workerUrl, createWorkerRuntime spawns an equivalent Blob worker.
import { runWorker } from "./rustmotion.js";

runWorker();
