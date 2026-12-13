// Wave 16: viewport manipulation overlay + panel.
//
// Honest scope: the editor preview is frame streaming, not an
// embedded GPU viewport. This overlay projects scene-graph node
// bounds and gizmo handles with the viewport camera math from
// viewport.ts over the streamed frame / demo schematic; every
// project change is emitted as a typed Edit (validated, undoable)
// through the same store path as every other panel. The viewport
// never forks the scene model.

import { useMemo, useState } from "react";
import type { Translate } from "./i18n";
import { evaluateEditorNodes, nodeKindLabel } from "./nodes";
import type { Edit, Project, Vec3 } from "./types";
import {
  DEBUG_VIEWS,
  FIRST_RUN_TOUR,
  VIEWPORT_MODES,
  addBookmark,
  applyBookmark,
  applyFraming,
  boundsCenter,
  clickSelect,
  compareSnapshots,
  createSnapshot,
  defaultVisibility,
  frameAll,
  frameSelected,
  gizmoBasis,
  gizmoHandles,
  gridOverlay,
  hideNodes,
  isolateNodes,
  lockNodes,
  marqueeSelect,
  measureDistance,
  orbitCamera,
  panCamera,
  perfOverlayLines,
  pivotPoint,
  presetCamera,
  projectPoint,
  qualityDescriptor,
  safeAreaOverlays,
  sceneStatsLines,
  showAllNodes,
  snapGround,
  soloNode,
  tourStep,
  visibleOverlays,
  zoomCamera,
  type SelectableNode,
  type ViewportSnapshot,
  type ViewportState,
  type VisibilityMap,
} from "./viewport";

export const VP_ASPECT = 16 / 9;

export interface VpNode extends SelectableNode {
  name: string;
  kindLabel: string;
  center: Vec3;
  transformPosition: Vec3;
}

/** Selectable node bounds from authored scene-graph nodes. */
export function vpNodes(project: Project): VpNode[] {
  const nodes = project.nodes ?? [];
  return evaluateEditorNodes(nodes)
    .filter((row) => row.node.uid)
    .map((row) => {
      const scale = row.worldTransform?.scale ?? { x: 1, y: 1, z: 1 };
      const local = row.node.local_bounds;
      const half = local
        ? {
            x: Math.max(0.05, ((local.max.x - local.min.x) / 2) * Math.abs(scale.x)),
            y: Math.max(0.05, ((local.max.y - local.min.y) / 2) * Math.abs(scale.y)),
            z: Math.max(0.05, ((local.max.z - local.min.z) / 2) * Math.abs(scale.z)),
          }
        : {
            x: Math.max(0.12, Math.abs(scale.x) * 0.5),
            y: Math.max(0.12, Math.abs(scale.y) * 0.5),
            z: Math.max(0.12, Math.abs(scale.z) * 0.5),
          };
      const c = row.worldPosition;
      return {
        uid: row.node.uid as string,
        name: row.node.name,
        kindLabel: nodeKindLabel(row.node.kind),
        kind: nodeKindLabel(row.node.kind),
        tags: row.node.tags ?? [],
        layers: row.node.layers ?? [],
        visible: row.effectiveVisible,
        locked: row.effectiveLocked,
        selectable: row.effectiveSelectable,
        center: c,
        transformPosition: row.node.transform.position,
        bounds: {
          min: { x: c.x - half.x, y: c.y - half.y, z: c.z - half.z },
          max: { x: c.x + half.x, y: c.y + half.y, z: c.z + half.z },
        },
      };
    });
}

function pct(ndc: number): number {
  return ((ndc + 1) / 2) * 100;
}

/** SVG manipulation overlay projected over the preview frame. */
export function ViewportOverlay(props: {
  project: Project;
  state: ViewportState;
  selectedUids: string[];
  visibility: VisibilityMap;
  agentUids: string[];
  fps: number;
  dropped: number;
}) {
  const { state } = props;
  const nodes = useMemo(() => vpNodes(props.project), [props.project]);
  const overlays = visibleOverlays(state);
  const selected = nodes.filter((n) => props.selectedUids.includes(n.uid));
  const pivot = pivotPoint(
    state.pivotMode,
    selected.map((n) => n.center),
    selected[0]?.center ?? null,
    { x: 0, y: 0, z: 0 },
  );
  const handles =
    selected.length > 0 && overlays.includes("gizmo")
      ? gizmoHandles(pivot, gizmoBasis(state.gizmoSpace), Math.max(0.6, state.camera.distance * 0.16))
      : null;
  const pivotScreen = projectPoint(pivot, state.camera, VP_ASPECT);
  const grid = state.gridVisible ? gridOverlay(1, 6) : null;
  const gridLines: [Vec3, Vec3][] = [];
  if (grid) {
    for (let i = -grid.extent; i <= grid.extent; i += grid.spacing) {
      gridLines.push([{ x: i, y: 0, z: -grid.extent }, { x: i, y: 0, z: grid.extent }]);
      gridLines.push([{ x: -grid.extent, y: 0, z: i }, { x: grid.extent, y: 0, z: i }]);
    }
  }
  const stats = sceneStatsLines({
    nodes: nodes.length,
    triangles: 0,
    bones: 0,
    textures: props.project.assets?.length ?? 0,
    particles: 0,
  });
  const perf = perfOverlayLines({
    frameMs: props.fps > 0 ? 1000 / props.fps : 0,
    fps: props.fps,
    drawCalls: nodes.length,
    memoryBytes: 0,
  });
  return (
    <>
      <svg
        className="vp-manip"
        viewBox="0 0 100 100"
        preserveAspectRatio="none"
        aria-label="Viewport manipulation overlay"
        role="img"
      >
        {gridLines.map((line, i) => {
          const a = projectPoint(line[0], state.camera, VP_ASPECT);
          const b = projectPoint(line[1], state.camera, VP_ASPECT);
          if (a.behind || b.behind) return null;
          return (
            <line
              key={i}
              className="vp-grid-line"
              x1={pct(a.ndc.x)}
              y1={pct(-a.ndc.y)}
              x2={pct(b.ndc.x)}
              y2={pct(-b.ndc.y)}
              vectorEffect="non-scaling-stroke"
            />
          );
        })}
        {nodes.map((node) => {
          const vis = props.visibility[node.uid];
          if (vis && !vis.visible) return null;
          const center = projectPoint(node.center, state.camera, VP_ASPECT);
          if (center.behind) return null;
          const corner = projectPoint(node.bounds.max, state.camera, VP_ASPECT);
          const w = Math.max(2.5, Math.abs(pct(corner.ndc.x) - pct(center.ndc.x)) * 2);
          const h = Math.max(3.5, Math.abs(pct(-corner.ndc.y) - pct(-center.ndc.y)) * 2);
          const isSelected = props.selectedUids.includes(node.uid);
          return (
            <g key={node.uid}>
              <rect
                className={isSelected ? "vp-node-selected" : "vp-node-box"}
                x={pct(center.ndc.x) - w / 2}
                y={pct(-center.ndc.y) - h / 2}
                width={w}
                height={h}
                vectorEffect="non-scaling-stroke"
              />
              {props.agentUids.includes(node.uid) && (
                <rect
                  className="vp-agent-flash"
                  x={pct(center.ndc.x) - w / 2 - 1}
                  y={pct(-center.ndc.y) - h / 2 - 1}
                  width={w + 2}
                  height={h + 2}
                  vectorEffect="non-scaling-stroke"
                />
              )}
              <text
                className="vp-node-label"
                x={pct(center.ndc.x) - w / 2}
                y={pct(-center.ndc.y) - h / 2 - 1}
              >
                {node.name}
              </text>
            </g>
          );
        })}
        {handles &&
          (["x", "y", "z"] as const).map((axis) => {
            const end = projectPoint(handles.axes[axis].end, state.camera, VP_ASPECT);
            if (end.behind || pivotScreen.behind) return null;
            return (
              <line
                key={axis}
                className={`vp-gizmo-axis vp-gizmo-${axis}`}
                x1={pct(pivotScreen.ndc.x)}
                y1={pct(-pivotScreen.ndc.y)}
                x2={pct(end.ndc.x)}
                y2={pct(-end.ndc.y)}
                vectorEffect="non-scaling-stroke"
              />
            );
          })}
        {handles && !pivotScreen.behind && (
          <circle
            className="vp-gizmo-center"
            cx={pct(pivotScreen.ndc.x)}
            cy={pct(-pivotScreen.ndc.y)}
            r={0.9}
            vectorEffect="non-scaling-stroke"
          />
        )}
        {overlays.includes("safe-area") &&
          safeAreaOverlays(VP_ASPECT).map((area) => (
            <rect
              key={area.label}
              className="vp-grid-line"
              fill="none"
              x={pct(area.rect.min.x)}
              y={pct(-area.rect.max.y)}
              width={pct(area.rect.max.x) - pct(area.rect.min.x)}
              height={pct(-area.rect.min.y) - pct(-area.rect.max.y)}
              vectorEffect="non-scaling-stroke"
            />
          ))}
      </svg>
      <div className="vp-hud" aria-label="Viewport heads-up display">
        <div className="vp-hud-title">
          {state.mode}
          {state.debugView ? ` · ${state.debugView}` : ""} · {state.gizmoMode}/
          {state.gizmoSpace} · pivot {state.pivotMode}
        </div>
        <div>
          cam yaw {((state.camera.yaw * 180) / Math.PI).toFixed(0)}° pitch{" "}
          {((state.camera.pitch * 180) / Math.PI).toFixed(0)}° dist{" "}
          {state.camera.distance.toFixed(2)} · {state.camera.projection}
        </div>
        <div>{stats.join(" · ")}</div>
        <div>
          {perf[0]} · {perf[1]} · dropped {props.dropped}
        </div>
        <div>
          selected {props.selectedUids.length ? props.selectedUids.join(", ") : "—"}
        </div>
      </div>
    </>
  );
}

export function ViewportPanel(props: {
  project: Project;
  playhead: number;
  state: ViewportState;
  onState: (state: ViewportState) => void;
  selectedUids: string[];
  onSelectUids: (uids: string[]) => void;
  visibility: VisibilityMap;
  onVisibility: (map: VisibilityMap) => void;
  apply: (edit: Edit) => Promise<void>;
  t: Translate;
}) {
  const { state, t } = props;
  const nodes = useMemo(() => vpNodes(props.project), [props.project]);
  const [delta, setDelta] = useState<Vec3>({ x: 0.5, y: 0, z: 0 });
  const [bookmarkName, setBookmarkName] = useState("hero");
  const [snapshot, setSnapshot] = useState<ViewportSnapshot | null>(null);
  const [tourIndex, setTourIndex] = useState(0);
  const [status, setStatus] = useState("");
  const selected = nodes.filter((n) => props.selectedUids.includes(n.uid));
  const set = (patch: Partial<ViewportState>) => props.onState({ ...state, ...patch });
  const setCamera = (camera: ViewportState["camera"]) => set({ camera });

  const applyDelta = async () => {
    if (selected.length === 0) {
      setStatus("Select a node first (click in the list or marquee).");
      return;
    }
    for (const node of selected) {
      if (node.locked) {
        setStatus(`${node.name} is locked — transform rejected.`);
        return;
      }
    }
    const pivot = pivotPoint(
      state.pivotMode,
      selected.map((n) => n.center),
      selected[0]?.center ?? null,
      { x: 0, y: 0, z: 0 },
    );
    for (const node of selected) {
      const authored = (props.project.nodes ?? []).find((n) => n.uid === node.uid);
      if (!authored?.transform) continue;
      let position = {
        x: authored.transform.position.x + delta.x,
        y: authored.transform.position.y + delta.y,
        z: authored.transform.position.z + delta.z,
      };
      if (state.snap.enabled) {
        const step = state.snap.grid;
        position = {
          x: Math.round(position.x / step) * step,
          y: Math.round(position.y / step) * step,
          z: Math.round(position.z / step) * step,
        };
      }
      if (state.snap.ground) position = snapGround(position, state.snap.groundY);
      await props.apply({
        type: "setNodeTransform",
        uid: node.uid,
        transform: { ...authored.transform, position },
      });
    }
    setStatus(
      `Moved ${selected.length} node(s) by (${delta.x}, ${delta.y}, ${delta.z}) around pivot (${pivot.x.toFixed(2)}, ${pivot.y.toFixed(2)}, ${pivot.z.toFixed(2)}) — undoable edit.`,
    );
  };

  const measure =
    selected.length >= 2
      ? measureDistance(selected[0].center, selected[1].center)
      : null;
  const tour = tourStep(tourIndex);
  const quality = qualityDescriptor(state.quality);

  return (
    <div className="viewport-panel panel-body">
      <p className="muted">{t("viewportNote")}</p>
      <h4>{t("vpCamera")}</h4>
      <div className="vp-row">
        {(["perspective", "front", "side", "top"] as const).map((preset) => (
          <button
            key={preset}
            className="mini"
            onClick={() => setCamera(presetCamera(preset, state.camera))}
          >
            {preset}
          </button>
        ))}
        <select
          aria-label="Projection"
          value={state.camera.projection}
          onChange={(e) =>
            setCamera({
              ...state.camera,
              projection: e.target.value as ViewportState["camera"]["projection"],
            })
          }
        >
          <option value="perspective">perspective</option>
          <option value="orthographic">orthographic</option>
        </select>
        <button className="mini" onClick={() => setCamera(orbitCamera(state.camera, 0.3, 0.1))}>
          orbit
        </button>
        <button
          className="mini"
          onClick={() => setCamera(panCamera(state.camera, 24, 0, 540))}
        >
          pan
        </button>
        <button className="mini" onClick={() => setCamera(zoomCamera(state.camera, 1.25))}>
          zoom+
        </button>
        <button className="mini" onClick={() => setCamera(zoomCamera(state.camera, 0.8))}>
          zoom−
        </button>
        <button
          className="mini"
          onClick={() => {
            const framing = frameSelected(
              selected.map((n) => n.bounds),
              state.camera.fovDeg,
              VP_ASPECT,
            );
            if (framing) setCamera(applyFraming(state.camera, framing));
          }}
        >
          frame selected
        </button>
        <button
          className="mini"
          onClick={() => {
            const framing = frameAll(
              nodes.map((n) => n.bounds),
              state.camera.fovDeg,
              VP_ASPECT,
            );
            if (framing) setCamera(applyFraming(state.camera, framing));
          }}
        >
          frame all
        </button>
      </div>
      <h4>{t("vpGizmo")}</h4>
      <div className="vp-row">
        {(["translate", "rotate", "scale"] as const).map((mode) => (
          <button
            key={mode}
            className={state.gizmoMode === mode ? "vp-chip active" : "vp-chip"}
            onClick={() => set({ gizmoMode: mode })}
          >
            {mode}
          </button>
        ))}
        {(["world", "local", "parent"] as const).map((space) => (
          <button
            key={space}
            className={state.gizmoSpace === space ? "vp-chip active" : "vp-chip"}
            onClick={() => set({ gizmoSpace: space })}
          >
            {space}
          </button>
        ))}
        <select
          aria-label="Pivot mode"
          value={state.pivotMode}
          onChange={(e) => set({ pivotMode: e.target.value as ViewportState["pivotMode"] })}
        >
          <option value="median">median pivot</option>
          <option value="active">active pivot</option>
          <option value="origin">origin pivot</option>
          <option value="cursor">cursor pivot</option>
        </select>
        <label>
          <input
            type="checkbox"
            checked={state.snap.enabled}
            onChange={(e) => set({ snap: { ...state.snap, enabled: e.target.checked } })}
          />{" "}
          snap {state.snap.grid}
        </label>
        <label>
          <input
            type="checkbox"
            checked={state.snap.ground}
            onChange={(e) => set({ snap: { ...state.snap, ground: e.target.checked } })}
          />{" "}
          ground
        </label>
      </div>
      <div className="vp-row" aria-label="Numeric transform delta">
        {(["x", "y", "z"] as const).map((axis) => (
          <label key={axis}>
            {axis}
            <input
              type="number"
              step={0.1}
              value={delta[axis]}
              aria-label={`Delta ${axis}`}
              onChange={(e) => setDelta({ ...delta, [axis]: Number(e.target.value) })}
            />
          </label>
        ))}
        <button className="mini" onClick={() => void applyDelta()}>
          apply transform
        </button>
        {measure !== null && <span className="muted">distance {measure.toFixed(3)}</span>}
      </div>
      <h4>{t("vpSelection")}</h4>
      <div className="vp-row">
        {nodes.slice(0, 10).map((node) => (
          <button
            key={node.uid}
            className={props.selectedUids.includes(node.uid) ? "vp-chip active" : "vp-chip"}
            title={`${node.kindLabel} · ${node.uid}`}
            onClick={(e) =>
              props.onSelectUids(
                e.shiftKey
                  ? props.selectedUids.includes(node.uid)
                    ? props.selectedUids.filter((u) => u !== node.uid)
                    : [...props.selectedUids, node.uid]
                  : [node.uid],
              )
            }
          >
            {node.name}
          </button>
        ))}
      </div>
      <div className="vp-row">
        <button
          className="mini"
          onClick={() =>
            props.onSelectUids(
              marqueeSelect(nodes, state.camera, VP_ASPECT, {
                min: { x: -0.8, y: -0.8 },
                max: { x: 0.8, y: 0.8 },
              }),
            )
          }
        >
          marquee center
        </button>
        <button
          className="mini"
          onClick={() => {
            const uid = clickSelect(nodes, state.camera, VP_ASPECT, { x: 0, y: 0 }, 0.6);
            if (uid) props.onSelectUids([uid]);
          }}
        >
          pick center
        </button>
        <button
          className="mini"
          onClick={() =>
            props.onVisibility(
              isolateNodes(props.visibility, props.selectedUids),
            )
          }
        >
          isolate
        </button>
        <button
          className="mini"
          onClick={() =>
            props.selectedUids[0] &&
            props.onVisibility(soloNode(props.visibility, props.selectedUids[0]))
          }
        >
          solo
        </button>
        <button
          className="mini"
          onClick={() => props.onVisibility(hideNodes(props.visibility, props.selectedUids))}
        >
          hide
        </button>
        <button
          className="mini"
          onClick={() =>
            props.onVisibility(lockNodes(props.visibility, props.selectedUids, true))
          }
        >
          lock
        </button>
        <button
          className="mini"
          onClick={() =>
            props.onVisibility(showAllNodes(defaultVisibility(nodes.map((n) => n.uid))))
          }
        >
          show all
        </button>
      </div>
      <h4>
        {t("vpBookmarks")} · {t("vpSnapshot")}
      </h4>
      <div className="vp-row">
        <input
          value={bookmarkName}
          aria-label="Bookmark name"
          onChange={(e) => setBookmarkName(e.target.value)}
        />
        <button
          className="mini"
          onClick={() => set(addBookmark(state, bookmarkName || "bookmark"))}
        >
          add bookmark
        </button>
        {state.bookmarks.map((bookmark) => (
          <button
            key={bookmark.name}
            className="vp-chip"
            onClick={() => { const next = applyBookmark(state, bookmark.name); if (next) props.onState(next); }}
          >
            {bookmark.name}
          </button>
        ))}
        <button
          className="mini"
          onClick={() => {
            const snap = createSnapshot(state, {
              frame: props.playhead,
              selection: props.selectedUids,
            });
            if (snapshot) {
              const cmp = compareSnapshots(snapshot, snap);
              setStatus(
                cmp.identical
                  ? "Snapshot identical to previous."
                  : `Snapshot changed: ${cmp.changedFields.join(", ")}`,
              );
            } else {
              setStatus(`Snapshot ${snap.id} captured for A/B compare.`);
            }
            setSnapshot(snap);
          }}
        >
          snapshot / A-B
        </button>
      </div>
      <h4>{t("vpStats")}</h4>
      <div className="vp-row">
        <select
          aria-label="Viewport mode"
          value={state.mode}
          onChange={(e) => set({ mode: e.target.value as ViewportState["mode"] })}
        >
          {VIEWPORT_MODES.map((mode) => (
            <option key={mode} value={mode}>
              {mode}
            </option>
          ))}
        </select>
        <select
          aria-label="Debug view"
          value={state.debugView ?? ""}
          onChange={(e) =>
            set({
              debugView: (e.target.value || null) as ViewportState["debugView"],
            })
          }
        >
          <option value="">no debug view</option>
          {DEBUG_VIEWS.map((view) => (
            <option key={view} value={view}>
              {view}
            </option>
          ))}
        </select>
        <select
          aria-label="Preview quality"
          value={state.quality}
          onChange={(e) => set({ quality: e.target.value as ViewportState["quality"] })}
        >
          <option value="blocking">blocking</option>
          <option value="animation">animation</option>
          <option value="lighting">lighting</option>
          <option value="final">final</option>
        </select>
        <select
          aria-label="Layout"
          value={state.layout}
          onChange={(e) => set({ layout: e.target.value as ViewportState["layout"] })}
        >
          <option value="single">single view</option>
          <option value="quad">quad view</option>
        </select>
        <label>
          <input
            type="checkbox"
            checked={state.focusMode}
            onChange={(e) => set({ focusMode: e.target.checked })}
          />{" "}
          focus
        </label>
        <span className="muted">
          render scale {quality.renderScale} · overlays {visibleOverlays(state).join(", ")}
        </span>
      </div>
      <p className="muted">
        {t("vpTour")} {tourIndex + 1}/{FIRST_RUN_TOUR.length}: {tour.title} — {tour.body}{" "}
        <button
          className="mini"
          onClick={() => setTourIndex((tourIndex + 1) % FIRST_RUN_TOUR.length)}
        >
          next
        </button>
      </p>
      {status && <p className="muted" role="status">{status}</p>}
      <p className="muted">
        bounds center of selection:{" "}
        {selected[0]
          ? (() => {
              const c = boundsCenter(selected[0].bounds);
              return `(${c.x.toFixed(2)}, ${c.y.toFixed(2)}, ${c.z.toFixed(2)})`;
            })()
          : "—"}
      </p>
    </div>
  );
}
