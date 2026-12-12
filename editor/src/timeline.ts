// Timeline geometry: pure math shared by the timeline component
// and its unit tests. Frames are the unit of truth everywhere;
// pixels are only a view.

export interface ClipSpan {
  start: number;
  duration: number;
}

export function frameToPx(frame: number, pxPerFrame: number): number {
  return frame * pxPerFrame;
}

export function pxToFrame(px: number, pxPerFrame: number): number {
  return Math.round(px / Math.max(pxPerFrame, 0.01));
}

export function frameToTimecode(frame: number, fps: number): string {
  const totalSeconds = frame / Math.max(fps, 1);
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = Math.floor(totalSeconds % 60);
  const frames = frame % Math.max(fps, 1);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${pad(minutes)}:${pad(seconds)}:${pad(frames)}`;
}

/**
 * Snap a frame to the nearest candidate within `threshold` frames
 * (playhead, other clip edges, grid). Returns the frame unchanged
 * when nothing is close enough or snapping is off.
 */
export function snapFrame(
  frame: number,
  candidates: number[],
  threshold: number,
  enabled: boolean,
): number {
  if (!enabled) return frame;
  let best = frame;
  let bestDistance = threshold + 1;
  for (const candidate of candidates) {
    const distance = Math.abs(candidate - frame);
    if (distance <= threshold && distance < bestDistance) {
      best = candidate;
      bestDistance = distance;
    }
  }
  return best;
}

export function gridCandidates(durationFrames: number, step: number): number[] {
  const out: number[] = [];
  for (let f = 0; f <= durationFrames; f += step) out.push(f);
  return out;
}

/** Clamp a move so the clip stays inside [0, durationFrames]. */
export function clampMove(span: ClipSpan, newStart: number, durationFrames: number): ClipSpan {
  const start = Math.max(0, Math.min(newStart, Math.max(0, durationFrames - span.duration)));
  return { start, duration: span.duration };
}

/**
 * Clamp a trim. `edge` is which side is being dragged; the other
 * edge stays fixed. Minimum duration is 1 frame; the clip cannot
 * leave [0, durationFrames].
 */
export function clampTrim(
  span: ClipSpan,
  edge: "left" | "right",
  newEdgeFrame: number,
  durationFrames: number,
): ClipSpan {
  const end = span.start + span.duration;
  if (edge === "left") {
    const start = Math.max(0, Math.min(newEdgeFrame, end - 1));
    return { start, duration: end - start };
  }
  const newEnd = Math.max(span.start + 1, Math.min(newEdgeFrame, durationFrames));
  return { start: span.start, duration: newEnd - span.start };
}

/** Ruler tick step (frames) so labels stay readable at any zoom. */
export function rulerStep(pxPerFrame: number, fps: number): number {
  const steps = [1, 5, 10, 15, fps, fps * 2, fps * 5, fps * 10, fps * 30];
  for (const step of steps) {
    if (step * pxPerFrame >= 64) return step;
  }
  return fps * 60;
}
