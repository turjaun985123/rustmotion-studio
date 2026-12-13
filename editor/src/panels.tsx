import {
  useEffect,
  useMemo,
  useRef,
  useState,
  type PointerEvent as ReactPointerEvent,
} from "react";
import {
  activeShotAtFrame,
  animValueRange,
  blendTreeWeights,
  curveTimeToX,
  curveValueToY,
  normalizeAnimationSystem,
  evaluateAnimTrackComponent,
  fitCurveView,
  flattenLayerTracks,
  hasAnimationData,
  normalizeValue,
  parameterValueAtFrame,
  sampleAnimTrack,
  stateMachineGraph,
  valueComponents,
  type CurveView,
} from "./animation";
import {
  assetKind,
  formatBytes,
  shortSha,
  type AssetInfo,
} from "./assets";
import {
  actingSystemForProject,
  beatActiveAt,
  blendSpacePoint,
  blendSpaceWeights,
  blinkAt,
  characterSummary,
  dialogueAtFrame,
  emotionWeightAt,
  facialSliderRows,
  gestureWeightAt,
  hasActingData,
  locomotionAt,
  propAttachedAt,
  saccadeAt,
  visemeAt,
} from "./character";
import {
  colliderKind,
  debugOverlayEdit,
  hasSimulationData,
  qualityBudget,
  ragdollWeightAt,
  simulationForProject,
  simulationSummary,
  validateSimulation,
} from "./simulation";
import { filterCommands } from "./commands";
import {
  boneTreeRows,
  detectRole,
  facialValueAt,
  filterBones,
  ikTargetAt,
  ikWeightAt,
  normalizeRig,
  poseBlendWeightAt,
  rigSummary,
  weightColorCss,
} from "./rig";
import {
  commentJumpFrame,
  diffChangeSymbol,
  formatPluginOutput,
  groupComments,
  groupDiffChanges,
  initialTemplateValues,
  isResolved,
  setTemplateValue,
  templateInstantiateArgs,
  validateTemplateForm,
  type PluginInfo,
  type ProjectDiff,
  type ReviewComment,
  type TemplateFormValues,
  type TemplateInfo,
} from "./collab";
import {
  addKey,
  deleteKey,
  easingName,
  frameToTime,
  moveKey,
  sampleCurve,
  sampleTrack,
  setKeyEasing,
  sortKeys,
  timeToFrame,
  valueRange,
  type Axis,
} from "./curves";
import { ColorField, NumField, ToggleField, Vec3Fields, colorCss } from "./fields";
import type { Translate } from "./i18n";
import {
  SAMPLE_SCRIPT,
  formatScriptOutput,
  type ScriptResult,
} from "./script";
import type { LoopRegion, StoreError, StoreEvent } from "./store";
import {
  DOCK_ZONES,
  FONT_SCALES,
  LAYOUT_PRESETS,
  PLUGIN_PANEL_EXAMPLE,
  TEST_IDS,
  THEME_NAMES,
  TOUR_STEPS,
  applySavedFilter,
  cheatSheetRows,
  movePanel,
  parseSavedFilters,
  pendingApprovals,
  planBatchEdit,
  renderQueueSummary,
  searchEntities,
  serializeSavedFilters,
  tourProgress,
  upsertSavedFilter,
  validatePluginPanel,
  validateThemeTokens,
  THEMES,
  type AgentEvent,
  type Appearance,
  type ApprovalRequest,
  type BatchEntity,
  type BatchOperation,
  type CommandUsage,
  type DockZone,
  type HealthSummary,
  type LayoutPresetName,
  type LayoutState,
  type PanelId,
  type RenderAction,
  type RenderQueue,
  type SavedFilter,
  type SearchEntity,
  type SearchKind,
  type ShortcutBindings,
  type StructuredError,
  type ThemeName,
  type UndoHistory,
} from "./workflows";
import { frameToTimecode } from "./timeline";
import {
  defaultLightColor,
  normalizeLights,
  type AnimTrack,
  type AnimatedProperty,
  type Easing,
  type Edit,
  type Lights,
  type LightsInput,
  type LightUnits,
  type LoopMode,
  type Marker,
  type Project,
  type Region,
  type Selection,
  type Vec3,
  type Vec3Keyframe,
} from "./types";

// Wave 4 panels: asset browser, keyframe curve editor, markers /
// regions, session activity log, command palette, shortcuts
// overlay, lights inspector, structured error panel.

export const ASSET_DRAG_TYPE = "application/x-rustmotion-asset";

// ---- Asset browser ------------------------------------------------

export function AssetBrowser(props: {
  assets: AssetInfo[];
  tauri: boolean;
  t: Translate;
  onImport: () => void;
  onRelink: (asset: AssetInfo) => void;
  onInspect: (path: string) => void;
}) {
  const [search, setSearch] = useState("");
  const [kind, setKind] = useState("all");
  const kinds = useMemo(
    () => [...new Set(props.assets.map((a) => assetKind(a)))].sort(),
    [props.assets],
  );
  const shown = props.assets.filter(
    (a) =>
      (kind === "all" || assetKind(a) === kind) &&
      (search.trim() === "" ||
        a.path.toLowerCase().includes(search.trim().toLowerCase()) ||
        a.id.toLowerCase().includes(search.trim().toLowerCase())),
  );
  return (
    <section className="panel asset-browser" aria-label={props.t("assets")}>
      <h3>
        {props.t("assets")}
        <button
          className="mini scene-add"
          onClick={props.onImport}
          title={props.t("importAsset")}
          aria-label={props.t("importAsset")}
        >
          + Import
        </button>
      </h3>
      <div className="asset-tools">
        <input
          type="search"
          value={search}
          placeholder={props.t("searchAssets")}
          aria-label={props.t("searchAssets")}
          onChange={(e) => setSearch(e.target.value)}
        />
        <select
          value={kind}
          aria-label="Asset kind filter"
          onChange={(e) => setKind(e.target.value)}
        >
          <option value="all">{props.t("allKinds")}</option>
          {kinds.map((k) => (
            <option key={k} value={k}>
              {k}
            </option>
          ))}
        </select>
      </div>
      <ul className="plain asset-list">
        {shown.map((asset) => (
          <li
            key={`${asset.uid}-${asset.path}`}
            className="asset-row"
            draggable
            title={`${asset.path} — drag onto the timeline to place`}
            onDragStart={(e) => {
              e.dataTransfer.setData(
                ASSET_DRAG_TYPE,
                JSON.stringify({ id: asset.id, path: asset.path, kind: assetKind(asset) }),
              );
              e.dataTransfer.effectAllowed = "copy";
            }}
          >
            <span className={`asset-status status-${asset.status}`}>{asset.status}</span>
            <span className="asset-main">
              <span className="asset-path">{asset.path}</span>
              <span className="asset-meta muted">
                {assetKind(asset)} · {props.tauri ? formatBytes(asset.size_bytes) : "size ?"} ·
                sha {shortSha(asset.sha256 ?? asset.expected_sha256)}
              </span>
            </span>
            {(asset.status === "missing" || asset.status === "modified") && (
              <button
                className="mini warn"
                onClick={() => props.onRelink(asset)}
                aria-label={`${props.t("relink")} ${asset.path}`}
              >
                {props.t("relink")}
              </button>
            )}
            {asset.path.toLowerCase().endsWith(".glb") && (
              <button
                className="mini"
                onClick={() => props.onInspect(asset.path)}
                aria-label={`Inspect ${asset.path}`}
              >
                inspect
              </button>
            )}
          </li>
        ))}
        {shown.length === 0 && <li className="muted">No assets match.</li>}
      </ul>
      <p className="muted asset-note">
        {props.tauri
          ? "Import copies the file into the project (never linked)."
          : props.t("demoAssetNote")}
      </p>
    </section>
  );
}

// ---- Keyframe curve editor ----------------------------------------

const AXIS_COLORS: Record<Axis, string> = { x: "#ff7a7a", y: "#7ee2a0", z: "#6db3ff" };
const PROPERTY_LABELS: Record<AnimatedProperty, string> = {
  Position: "Position",
  RotationEulerDeg: "Rotation °",
  Scale: "Scale",
};

export function KeyframePanel(props: {
  /** Selected scene as a Project view. */
  project: Project;
  fps: number;
  sceneDurationFrames: number;
  /** Scene-local playhead frame. */
  playheadLocal: number;
  apply: (edit: Edit) => Promise<void>;
  onStatus: (message: string) => void;
  t: Translate;
}) {
  const { project } = props;
  const firstTrack = project.tracks[0];
  const [target, setTarget] = useState<string>(firstTrack?.target ?? project.objects[0]?.id ?? "");
  const [property, setProperty] = useState<AnimatedProperty>(firstTrack?.property ?? "Position");
  const [selectedKey, setSelectedKey] = useState(0);
  const [dragKeys, setDragKeys] = useState<Vec3Keyframe[] | null>(null);
  const [width, setWidth] = useState(520);
  const wrapRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const el = wrapRef.current;
    if (!el) return;
    const measure = () => setWidth(Math.max(280, el.clientWidth - 4));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  // Keep target valid when the scene/project changes under us.
  useEffect(() => {
    if (!project.objects.some((o) => o.id === target)) {
      setTarget(project.tracks[0]?.target ?? project.objects[0]?.id ?? "");
    }
  }, [project, target]);

  const track = project.tracks.find((tr) => tr.target === target && tr.property === property);
  const loopMode: LoopMode = track?.loop_mode ?? "Once";
  const keys = dragKeys ?? track?.keys ?? [];
  const height = 132;
  const durationSec = Math.max(0.1, frameToTime(props.sceneDurationFrames, props.fps));
  const range = valueRange(keys);
  const xFor = (time: number) => (time / durationSec) * width;
  const yFor = (value: number) =>
    height - ((value - range.min) / (range.max - range.min)) * height;
  const timeFor = (x: number) => Math.max(0, Math.min(durationSec, (x / width) * durationSec));
  const valueFor = (y: number) =>
    range.min + ((height - y) / height) * (range.max - range.min);

  const commit = (nextKeys: Vec3Keyframe[], nextLoop: LoopMode = loopMode) => {
    if (!target) return;
    void props.apply({
      type: "setTrackKeys",
      target,
      property,
      keys: sortKeys(nextKeys),
      loop_mode: nextLoop,
    });
  };

  const currentValue = (): Vec3 => {
    const object = project.objects.find((o) => o.id === target);
    if (!object) return { x: 0, y: 0, z: 0 };
    if (property === "Position") return { ...object.transform.position };
    if (property === "RotationEulerDeg") return { ...object.transform.rotation_euler_deg };
    return { ...object.transform.scale };
  };

  const addKeyAt = (time: number) => {
    const value = keys.length > 0 ? sampleTrack(keys, time, loopMode) : currentValue();
    const next = addKey(keys, { time, value, easing: "Smoothstep" });
    setSelectedKey(next.findIndex((k) => Math.abs(k.time - time) < 1e-9));
    commit(next);
  };

  const startKeyDrag = (e: ReactPointerEvent, index: number, axis: Axis) => {
    e.preventDefault();
    e.stopPropagation();
    setSelectedKey(index);
    const svg = (e.currentTarget as Element).closest("svg");
    if (!svg) return;
    const rect = svg.getBoundingClientRect();
    let current = keys;
    const move = (ev: PointerEvent) => {
      const time = timeFor(ev.clientX - rect.left);
      const value = { ...current[index].value, [axis]: valueFor(ev.clientY - rect.top) };
      current = moveKey(keys, index, time, value);
      setDragKeys(current);
    };
    const up = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      setDragKeys(null);
      commit(current);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };

  const selected = keys[Math.min(selectedKey, Math.max(0, keys.length - 1))];
  const selectedEasing: Easing = selected?.easing ?? "Linear";

  return (
    <div
      className="keyframe-panel"
      tabIndex={0}
      aria-label={props.t("keyframes")}
      onKeyDown={(e) => {
        if ((e.key === "Delete" || e.key === "Backspace") && selected) {
          e.preventDefault();
          e.stopPropagation();
          // Deleting the last key sends empty keys, which
          // removes the track (backend semantics).
          commit(deleteKey(keys, Math.min(selectedKey, keys.length - 1)));
          setSelectedKey(0);
        }
      }}
    >
      <div className="keyframe-tools">
        <label>
          Object
          <select
            value={target}
            aria-label="Keyframe target object"
            onChange={(e) => {
              setTarget(e.target.value);
              setSelectedKey(0);
            }}
          >
            {project.objects.map((o) => (
              <option key={o.id} value={o.id}>
                {o.id}
              </option>
            ))}
          </select>
        </label>
        <label>
          {props.t("property")}
          <select
            value={property}
            aria-label="Keyframe property"
            onChange={(e) => {
              setProperty(e.target.value as AnimatedProperty);
              setSelectedKey(0);
            }}
          >
            {(Object.keys(PROPERTY_LABELS) as AnimatedProperty[]).map((p) => (
              <option key={p} value={p}>
                {PROPERTY_LABELS[p]}
              </option>
            ))}
          </select>
        </label>
        <label>
          {props.t("loopMode")}
          <select
            value={loopMode}
            aria-label="Track loop mode"
            onChange={(e) => {
              if (keys.length === 0) {
                props.onStatus("Add a keyframe first, then set the loop mode.");
                return;
              }
              commit(keys, e.target.value as LoopMode);
            }}
          >
            <option>Once</option>
            <option>Loop</option>
            <option>PingPong</option>
          </select>
        </label>
        <button
          className="mini"
          onClick={() => addKeyAt(frameToTime(props.playheadLocal, props.fps))}
          aria-label="Add keyframe at playhead"
        >
          + Key @ {props.playheadLocal}f
        </button>
        <span className="muted">
          {keys.length} keys · drag points · double-click adds · Del removes
        </span>
      </div>
      <div ref={wrapRef} className="curve-wrap">
        <svg
          width={width}
          height={height}
          className="curve-svg"
          role="img"
          aria-label={`${target} ${PROPERTY_LABELS[property]} curve, ${keys.length} keyframes`}
          onDoubleClick={(e) => {
            const rect = (e.currentTarget as SVGSVGElement).getBoundingClientRect();
            addKeyAt(timeFor(e.clientX - rect.left));
          }}
        >
          {[0.25, 0.5, 0.75].map((f) => (
            <line
              key={f}
              x1={0}
              x2={width}
              y1={height * f}
              y2={height * f}
              className="curve-grid"
            />
          ))}
          <line
            x1={xFor(frameToTime(props.playheadLocal, props.fps))}
            x2={xFor(frameToTime(props.playheadLocal, props.fps))}
            y1={0}
            y2={height}
            className="curve-playhead"
          />
          {keys.length > 0 &&
            (["x", "y", "z"] as Axis[]).map((axis) => (
              <polyline
                key={axis}
                fill="none"
                stroke={AXIS_COLORS[axis]}
                strokeWidth={1.8}
                points={sampleCurve(keys, axis, 0, durationSec, 140, loopMode)
                  .map((p) => `${xFor(p.time).toFixed(1)},${yFor(p.value).toFixed(1)}`)
                  .join(" ")}
              />
            ))}
          {keys.map((key, index) =>
            (["x", "y", "z"] as Axis[]).map((axis) => (
              <circle
                key={`${index}-${axis}`}
                cx={xFor(key.time)}
                cy={yFor(key.value[axis])}
                r={index === selectedKey ? 5 : 3.6}
                fill={AXIS_COLORS[axis]}
                stroke={index === selectedKey ? "#fff" : "none"}
                strokeWidth={1.4}
                className="curve-key"
                onPointerDown={(e) => startKeyDrag(e, index, axis)}
              >
                <title>
                  {axis} key {index + 1} · frame {timeToFrame(key.time, props.fps)} ·{" "}
                  {key.value[axis].toFixed(3)}
                </title>
              </circle>
            )),
          )}
        </svg>
        {keys.length === 0 && (
          <p className="muted curve-empty">
            No {PROPERTY_LABELS[property]} track on {target || "—"} yet. Add a key at the
            playhead or double-click the curve.
          </p>
        )}
      </div>
      {selected && (
        <div className="keyframe-tools easing-tools">
          <span>
            Key {Math.min(selectedKey, keys.length - 1) + 1} · frame{" "}
            {timeToFrame(selected.time, props.fps)} · ({selected.value.x.toFixed(2)},{" "}
            {selected.value.y.toFixed(2)}, {selected.value.z.toFixed(2)})
          </span>
          <label>
            {props.t("easing")}
            <select
              value={easingName(selectedEasing)}
              aria-label="Selected key easing"
              onChange={(e) => {
                const name = e.target.value;
                const easing: Easing =
                  name === "Bezier"
                    ? { Bezier: { x1: 0.42, y1: 0, x2: 0.58, y2: 1 } }
                    : (name as Easing);
                commit(setKeyEasing(keys, Math.min(selectedKey, keys.length - 1), easing));
              }}
            >
              <option>Linear</option>
              <option>Step</option>
              <option>Smoothstep</option>
              <option>Cubic</option>
              <option>Bezier</option>
            </select>
          </label>
          {typeof selectedEasing === "object" &&
            (["x1", "y1", "x2", "y2"] as const).map((handle) => (
              <NumField
                key={handle}
                label={handle}
                value={selectedEasing.Bezier[handle]}
                step={0.05}
                onCommit={(v) =>
                  commit(
                    setKeyEasing(keys, Math.min(selectedKey, keys.length - 1), {
                      Bezier: { ...selectedEasing.Bezier, [handle]: v },
                    }),
                  )
                }
              />
            ))}
          <span className="axis-legend">
            <i style={{ background: AXIS_COLORS.x }} />x
            <i style={{ background: AXIS_COLORS.y }} />y
            <i style={{ background: AXIS_COLORS.z }} />z
          </span>
        </div>
      )}
      {hasAnimationData(project.animation) &&
        flattenLayerTracks(normalizeAnimationSystem(project.animation)).length >
          0 && (
          <>
            <h4 className="collab-group-head">{props.t("unifiedCurves")}</h4>
            <UnifiedCurveView
              tracks={flattenLayerTracks(
                normalizeAnimationSystem(project.animation),
              ).map((entry) => entry.track)}
              durationSec={durationSec}
              playheadTime={frameToTime(props.playheadLocal, props.fps)}
              height={96}
            />
          </>
        )}
    </div>
  );
}

// ---- Markers & regions --------------------------------------------

export function MarkersPanel(props: {
  markers: Marker[];
  regions: Region[];
  playhead: number;
  loopRegion: LoopRegion | null;
  inPoint: number | null;
  outPoint: number | null;
  apply: (edit: Edit) => Promise<void>;
  onJump: (frame: number) => void;
  onAddMarker: () => void;
  onAddRegion: () => void;
  onSetLoop: (region: LoopRegion | null) => void;
  t: Translate;
}) {
  const { apply } = props;
  return (
    <div className="markers-panel">
      <div className="keyframe-tools">
        <button className="mini" onClick={props.onAddMarker} aria-label={props.t("addMarker")}>
          + {props.t("addMarker")} (M)
        </button>
        <button className="mini" onClick={props.onAddRegion} aria-label={props.t("addRegion")}>
          + {props.t("addRegion")}
        </button>
        <span className="muted">
          in {props.inPoint ?? "—"} · out {props.outPoint ?? "—"} (I/O) · loop{" "}
          {props.loopRegion
            ? `${props.loopRegion.label} ${props.loopRegion.start}..${props.loopRegion.end}`
            : "off"}{" "}
          (L)
        </span>
      </div>
      <ul className="plain marker-list">
        {props.markers.map((marker, index) => (
          <li key={marker.uid ?? index} className="marker-row">
            <span className="marker-dot" style={{ background: colorCss(marker.color) }} />
            <input
              defaultValue={marker.name}
              key={marker.name}
              aria-label={`Marker ${index + 1} name`}
              onBlur={(e) => {
                if (e.target.value.trim() && e.target.value !== marker.name) {
                  void apply({
                    type: "updateMarker",
                    index,
                    name: e.target.value,
                    frame: marker.frame,
                    color: marker.color,
                  });
                }
              }}
              onKeyDown={(e) => {
                if (e.key === "Enter") (e.target as HTMLInputElement).blur();
              }}
            />
            <span className="muted">@{marker.frame}f</span>
            <button className="mini" onClick={() => props.onJump(marker.frame)} aria-label={`Jump to marker ${marker.name}`}>
              jump
            </button>
            <button
              className="mini"
              onClick={() => void apply({ type: "deleteMarker", index })}
              aria-label={`Delete marker ${marker.name}`}
            >
              del
            </button>
          </li>
        ))}
        {props.regions.map((region, index) => {
          const looping =
            props.loopRegion?.start === region.start_frame &&
            props.loopRegion?.end === region.end_frame;
          return (
            <li key={region.uid ?? `r${index}`} className="marker-row region-row">
              <span
                className="region-swatch"
                style={{ background: colorCss(region.color) }}
              />
              <input
                defaultValue={region.name}
                key={region.name}
                aria-label={`Region ${index + 1} name`}
                onBlur={(e) => {
                  if (e.target.value.trim() && e.target.value !== region.name) {
                    void apply({
                      type: "updateRegion",
                      index,
                      name: e.target.value,
                      start_frame: region.start_frame,
                      end_frame: region.end_frame,
                      color: region.color,
                    });
                  }
                }}
                onKeyDown={(e) => {
                  if (e.key === "Enter") (e.target as HTMLInputElement).blur();
                }}
              />
              <span className="muted">
                {region.start_frame}..{region.end_frame}f
              </span>
              <button
                className={looping ? "mini active" : "mini"}
                aria-pressed={looping}
                aria-label={`Loop region ${region.name}`}
                onClick={() =>
                  props.onSetLoop(
                    looping
                      ? null
                      : { start: region.start_frame, end: region.end_frame, label: region.name },
                  )
                }
              >
                {props.t("loopRegion")}
              </button>
              <button
                className="mini"
                onClick={() => void apply({ type: "deleteRegion", index })}
                aria-label={`Delete region ${region.name}`}
              >
                del
              </button>
            </li>
          );
        })}
        {props.markers.length === 0 && props.regions.length === 0 && (
          <li className="muted">No markers or regions yet — press M at the playhead.</li>
        )}
      </ul>
    </div>
  );
}

// ---- Session activity log ------------------------------------------

export function EventLogPanel(props: { events: StoreEvent[] }) {
  const shown = [...props.events].reverse();
  return (
    <div className="event-log" aria-label="Session activity">
      {shown.length === 0 && (
        <p className="muted">No session activity yet. Edits, saves and errors appear here.</p>
      )}
      <ul className="plain">
        {shown.map((event) => (
          <li key={event.seq} className={`event-row event-${event.kind}`}>
            <span className="event-kind">{event.kind}</span>
            <span className="event-summary">{event.summary}</span>
            <span className="muted event-time">
              {new Date(event.at).toLocaleTimeString()}
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}

// ---- Command palette ------------------------------------------------

export interface PaletteItem {
  id: string;
  title: string;
  keywords?: string;
  shortcut?: string;
  /** Wave 17: starred favorite + ranking badge (favorite/recent/suggested). */
  favorite?: boolean;
  badge?: string;
  run: () => void;
}

export function CommandPalette(props: {
  items: PaletteItem[];
  placeholder: string;
  onClose: () => void;
  onToggleFavorite?: (id: string) => void;
}) {
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);
  const results = useMemo<PaletteItem[]>(() => {
    const ranked = filterCommands(
      props.items.map((item) => ({ ...item, run: () => item.run() })),
      query,
    );
    return ranked
      .map((rankedItem) => props.items.find((item) => item.id === rankedItem.id))
      .filter((item): item is PaletteItem => item !== undefined);
  }, [props.items, query]);

  useEffect(() => {
    inputRef.current?.focus();
  }, []);
  useEffect(() => setActive(0), [query]);

  const choose = (index: number) => {
    const item = results[index];
    if (!item) return;
    props.onClose();
    item.run();
  };

  return (
    <div className="palette-backdrop" onClick={props.onClose}>
      <div
        className="palette"
        role="dialog"
        aria-modal="true"
        aria-label="Command palette"
        onClick={(e) => e.stopPropagation()}
      >
        <input
          ref={inputRef}
          value={query}
          placeholder={props.placeholder}
          aria-label={props.placeholder}
          role="combobox"
          aria-expanded="true"
          aria-controls="palette-list"
          aria-activedescendant={results[active] ? `palette-${results[active].id}` : undefined}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "ArrowDown") {
              e.preventDefault();
              setActive((a) => Math.min(results.length - 1, a + 1));
            } else if (e.key === "ArrowUp") {
              e.preventDefault();
              setActive((a) => Math.max(0, a - 1));
            } else if (e.key === "Enter") {
              e.preventDefault();
              choose(active);
            } else if (e.key === "Escape") {
              e.preventDefault();
              props.onClose();
            }
          }}
        />
        <ul className="plain palette-list" id="palette-list" role="listbox" aria-label="Commands">
          {results.map((item, index) => (
            <li
              key={item.id}
              id={`palette-${item.id}`}
              role="option"
              aria-selected={index === active}
              className={index === active ? "palette-item active" : "palette-item"}
              onMouseEnter={() => setActive(index)}
              onClick={() => choose(index)}
            >
              <span className="palette-title">
                {props.onToggleFavorite && (
                  <button
                    type="button"
                    className={item.favorite ? "palette-star active" : "palette-star"}
                    aria-label={`${item.favorite ? "Unfavorite" : "Favorite"} ${item.title}`}
                    aria-pressed={Boolean(item.favorite)}
                    data-testid={`palette-favorite-${item.id}`}
                    onClick={(e) => {
                      e.stopPropagation();
                      props.onToggleFavorite?.(item.id);
                    }}
                  >
                    {item.favorite ? "★" : "☆"}
                  </button>
                )}
                {item.title}
                {item.badge && <span className="palette-badge">{item.badge}</span>}
              </span>
              {item.shortcut && <kbd>{item.shortcut}</kbd>}
            </li>
          ))}
          {results.length === 0 && <li className="palette-item muted">No matching command</li>}
        </ul>
      </div>
    </div>
  );
}

// ---- Shortcuts overlay ----------------------------------------------

export const SHORTCUTS: [string, string][] = [
  ["Ctrl/Cmd+K", "Command palette"],
  ["Ctrl/Cmd+S", "Save"],
  ["Ctrl/Cmd+Z / Shift+Ctrl+Z", "Undo / redo"],
  ["Space", "Play / pause"],
  ["← / → (Shift = 10f)", "Step frame"],
  ["M", "Add marker at playhead"],
  ["[ / ]", "Previous / next marker"],
  ["I / O", "Set in / out point"],
  ["L", "Toggle loop region"],
  ["Delete", "Delete selection (or selected keyframe in curve panel)"],
  ["R", "Toggle review mode (edits locked)"],
  ["C", "Show comments panel"],
  ["?", "This shortcuts overlay"],
  ["Esc", "Close palette / overlay"],
];

export function ShortcutsOverlay(props: { onClose: () => void; t: Translate }) {
  return (
    <div className="palette-backdrop" onClick={props.onClose}>
      <div
        className="palette shortcuts"
        role="dialog"
        aria-modal="true"
        aria-label={props.t("shortcuts")}
        onClick={(e) => e.stopPropagation()}
      >
        <h3>{props.t("shortcuts")}</h3>
        <ul className="plain">
          {SHORTCUTS.map(([keys, label]) => (
            <li key={keys} className="shortcut-row">
              <kbd>{keys}</kbd>
              <span>{label}</span>
            </li>
          ))}
        </ul>
        <button onClick={props.onClose} aria-label="Close shortcuts">
          Close (Esc)
        </button>
      </div>
    </div>
  );
}

// ---- Structured error panel ------------------------------------------

export function ErrorPanel(props: {
  errors: StoreError[];
  onDismiss: (seq: number) => void;
}) {
  if (props.errors.length === 0) return null;
  return (
    <div className="error-panel" role="alert" aria-label="Errors">
      {props.errors.slice(-3).map((error) => (
        <div key={error.seq} className="error-row">
          <span className="error-code">{error.code}</span>
          <span className="error-message">{error.message}</span>
          <button
            className="mini"
            onClick={() => props.onDismiss(error.seq)}
            aria-label={`Dismiss error ${error.code}`}
          >
            dismiss
          </button>
        </div>
      ))}
    </div>
  );
}

// ---- Lights inspector -------------------------------------------------

export function LightsInspector(props: {
  lights: LightsInput;
  apply: (edit: Edit) => Promise<void>;
}) {
  const lights = normalizeLights(props.lights);
  const commit = (patch: Partial<Lights>) =>
    void props.apply({ type: "setLights", lights: { ...lights, ...patch } });
  const dir = lights.directional;
  const hemi = lights.hemisphere;
  return (
    <>
      <label className="field">
        <span>light units</span>
        <select
          value={lights.units}
          onChange={(e) => commit({ units: e.target.value as LightUnits })}
        >
          <option value="Legacy">legacy</option>
          <option value="Physical">physical (lux/candela/nits)</option>
        </select>
      </label>
      <h4>Directional</h4>
      <ToggleField
        label="directional"
        value={dir !== null}
        onCommit={(on) =>
          commit({
            directional: on
              ? {
                  uid: "",
                  id: "directional",
                  label: "",
                  group: "",
                  muted: false,
                  solo: false,
                  color_temperature_kelvin: null,
                  direction: { x: -0.4, y: 1, z: 0.35 },
                  color: defaultLightColor(),
                  intensity: 1,
                  cast_shadow: false,
                  shadow_bias: 0.0005,
                  shadow_extent: 8,
                }
              : null,
          })
        }
      />
      {dir && (
        <>
          <Vec3Fields
            label="direction"
            value={dir.direction}
            step={0.05}
            onCommit={(direction) => commit({ directional: { ...dir, direction } })}
          />
          <ColorField
            label="color"
            value={dir.color}
            onCommit={(color) => commit({ directional: { ...dir, color } })}
          />
          <NumField
            label="intensity"
            value={dir.intensity}
            step={0.1}
            onCommit={(intensity) => commit({ directional: { ...dir, intensity } })}
          />
          <ToggleField
            label="cast shadow"
            value={dir.cast_shadow}
            onCommit={(cast_shadow) => commit({ directional: { ...dir, cast_shadow } })}
          />
          <NumField
            label="shadow bias"
            value={dir.shadow_bias}
            step={0.0005}
            onCommit={(shadow_bias) => commit({ directional: { ...dir, shadow_bias } })}
          />
          <NumField
            label="shadow extent"
            value={dir.shadow_extent}
            step={0.5}
            onCommit={(shadow_extent) => commit({ directional: { ...dir, shadow_extent } })}
          />
          <ToggleField label="muted" value={dir.muted} onCommit={(muted) => commit({ directional: { ...dir, muted } })} />
          <ToggleField label="solo" value={dir.solo} onCommit={(solo) => commit({ directional: { ...dir, solo } })} />
          <NumField
            label="kelvin (0=off)"
            value={dir.color_temperature_kelvin ?? 0}
            step={100}
            onCommit={(v) =>
              commit({
                directional: {
                  ...dir,
                  color_temperature_kelvin: v > 0 ? v : null,
                },
              })
            }
          />
        </>
      )}
      <h4>Ambient</h4>
      <ColorField
        label="ambient color"
        value={lights.ambient.color}
        onCommit={(color) => commit({ ambient: { ...lights.ambient, color } })}
      />
      <NumField
        label="ambient intensity"
        value={lights.ambient.intensity}
        step={0.05}
        onCommit={(intensity) => commit({ ambient: { ...lights.ambient, intensity } })}
      />
      <h4>Hemisphere</h4>
      <ToggleField
        label="hemisphere"
        value={hemi !== null}
        onCommit={(on) =>
          commit({
            hemisphere: on
              ? {
                  label: "",
                  group: "",
                  muted: false,
                  solo: false,
                  sky_color: { r: 0.45, g: 0.6, b: 0.9, a: 1 },
                  ground_color: { r: 0.2, g: 0.28, b: 0.16, a: 1 },
                  intensity: 0.35,
                }
              : null,
          })
        }
      />
      {hemi && (
        <>
          <ColorField
            label="sky color"
            value={hemi.sky_color}
            onCommit={(sky_color) => commit({ hemisphere: { ...hemi, sky_color } })}
          />
          <ColorField
            label="ground color"
            value={hemi.ground_color}
            onCommit={(ground_color) => commit({ hemisphere: { ...hemi, ground_color } })}
          />
          <NumField
            label="hemi intensity"
            value={hemi.intensity}
            step={0.05}
            onCommit={(intensity) => commit({ hemisphere: { ...hemi, intensity } })}
          />
        </>
      )}
      <h4>
        Point lights{" "}
        <button
          className="mini"
          aria-label="Add point light"
          onClick={() =>
            commit({
              point: [
                ...lights.point,
                {
                  uid: "",
                  id: `point-${lights.point.length + 1}`,
                  label: "",
                  group: "",
                  muted: false,
                  solo: false,
                  color_temperature_kelvin: null,
                  position: { x: 0, y: 1.5, z: 0 },
                  color: defaultLightColor(),
                  intensity: 1,
                  range: 0,
                  cast_shadow: false,
                },
              ],
            })
          }
        >
          + add
        </button>
      </h4>
      {lights.point.map((point, index) => {
        const set = (patch: Partial<typeof point>) =>
          commit({
            point: lights.point.map((p, i) => (i === index ? { ...p, ...patch } : p)),
          });
        return (
          <div key={`${point.uid}-${index}`} className="light-block">
            <div className="light-head">
              <strong>{point.id || `point-${index + 1}`}</strong>
              <button
                className="mini"
                aria-label={`Remove point light ${index + 1}`}
                onClick={() => commit({ point: lights.point.filter((_, i) => i !== index) })}
              >
                remove
              </button>
            </div>
            <Vec3Fields label="position" value={point.position} onCommit={(position) => set({ position })} />
            <ColorField label="color" value={point.color} onCommit={(color) => set({ color })} />
            <NumField label="intensity" value={point.intensity} step={0.1} onCommit={(intensity) => set({ intensity })} />
            <NumField label="range (0=∞)" value={point.range} step={0.5} onCommit={(range) => set({ range })} />
            <ToggleField label="muted" value={point.muted} onCommit={(muted) => set({ muted })} />
            <ToggleField label="solo" value={point.solo} onCommit={(solo) => set({ solo })} />
            <NumField label="kelvin (0=off)" value={point.color_temperature_kelvin ?? 0} step={100} onCommit={(v) => set({ color_temperature_kelvin: v > 0 ? v : null })} />
          </div>
        );
      })}
      <h4>
        Spot lights{" "}
        <button
          className="mini"
          aria-label="Add spot light"
          onClick={() =>
            commit({
              spot: [
                ...lights.spot,
                {
                  uid: "",
                  id: `spot-${lights.spot.length + 1}`,
                  label: "",
                  group: "",
                  muted: false,
                  solo: false,
                  color_temperature_kelvin: null,
                  cast_shadow: false,
                  position: { x: 0, y: 3, z: 2 },
                  direction: { x: 0, y: -1, z: -0.4 },
                  color: defaultLightColor(),
                  intensity: 1,
                  range: 0,
                  inner_cone_degrees: 20,
                  outer_cone_degrees: 35,
                },
              ],
            })
          }
        >
          + add
        </button>
      </h4>
      {lights.spot.map((spot, index) => {
        const set = (patch: Partial<typeof spot>) =>
          commit({
            spot: lights.spot.map((s, i) => (i === index ? { ...s, ...patch } : s)),
          });
        return (
          <div key={`${spot.uid}-${index}`} className="light-block">
            <div className="light-head">
              <strong>{spot.id || `spot-${index + 1}`}</strong>
              <button
                className="mini"
                aria-label={`Remove spot light ${index + 1}`}
                onClick={() => commit({ spot: lights.spot.filter((_, i) => i !== index) })}
              >
                remove
              </button>
            </div>
            <Vec3Fields label="position" value={spot.position} onCommit={(position) => set({ position })} />
            <Vec3Fields label="direction" value={spot.direction} step={0.05} onCommit={(direction) => set({ direction })} />
            <ColorField label="color" value={spot.color} onCommit={(color) => set({ color })} />
            <NumField label="intensity" value={spot.intensity} step={0.1} onCommit={(intensity) => set({ intensity })} />
            <NumField label="range (0=∞)" value={spot.range} step={0.5} onCommit={(range) => set({ range })} />
            <NumField label="inner cone°" value={spot.inner_cone_degrees} onCommit={(inner_cone_degrees) => set({ inner_cone_degrees })} />
            <NumField label="outer cone°" value={spot.outer_cone_degrees} onCommit={(outer_cone_degrees) => set({ outer_cone_degrees })} />
            <ToggleField label="muted" value={spot.muted} onCommit={(muted) => set({ muted })} />
            <ToggleField label="solo" value={spot.solo} onCommit={(solo) => set({ solo })} />
            <NumField label="kelvin (0=off)" value={spot.color_temperature_kelvin ?? 0} step={100} onCommit={(v) => set({ color_temperature_kelvin: v > 0 ? v : null })} />
          </div>
        );
      })}
      <h4>
        Area lights{" "}
        <button
          className="mini"
          aria-label="Add area light"
          onClick={() =>
            commit({
              area: [
                ...lights.area,
                {
                  uid: "",
                  id: `area-${lights.area.length + 1}`,
                  label: "",
                  group: "",
                  muted: false,
                  solo: false,
                  color_temperature_kelvin: null,
                  position: { x: 2, y: 2.5, z: 2 },
                  direction: { x: -0.5, y: -0.6, z: -0.6 },
                  width: 3,
                  height: 2,
                  color: { r: 1, g: 1, b: 1, a: 1 },
                  intensity: 3,
                  range: 0,
                  cast_shadow: false,
                },
              ],
            })
          }
        >
          + add
        </button>
      </h4>
      {lights.area.map((area, index) => {
        const set = (patch: Partial<typeof area>) =>
          commit({
            area: lights.area.map((a, i) => (i === index ? { ...a, ...patch } : a)),
          });
        return (
          <div key={`${area.uid}-${index}`} className="light-block">
            <div className="light-head">
              <strong>{area.id || `area-${index + 1}`}</strong>
              <button
                className="mini"
                aria-label={`Remove area light ${index + 1}`}
                onClick={() => commit({ area: lights.area.filter((_, i) => i !== index) })}
              >
                remove
              </button>
            </div>
            <Vec3Fields label="position" value={area.position} onCommit={(position) => set({ position })} />
            <Vec3Fields label="direction" value={area.direction} step={0.05} onCommit={(direction) => set({ direction })} />
            <ColorField label="color" value={area.color} onCommit={(color) => set({ color })} />
            <NumField label="intensity" value={area.intensity} step={0.1} onCommit={(intensity) => set({ intensity })} />
            <NumField label="width" value={area.width} step={0.25} onCommit={(width) => set({ width })} />
            <NumField label="height" value={area.height} step={0.25} onCommit={(height) => set({ height })} />
            <NumField label="range (0=∞)" value={area.range} step={0.5} onCommit={(range) => set({ range })} />
            <ToggleField label="muted" value={area.muted} onCommit={(muted) => set({ muted })} />
            <ToggleField label="solo" value={area.solo} onCommit={(solo) => set({ solo })} />
            <NumField label="kelvin (0=off)" value={area.color_temperature_kelvin ?? 0} step={100} onCommit={(v) => set({ color_temperature_kelvin: v > 0 ? v : null })} />
          </div>
        );
      })}
    </>
  );
}

// ---- Wave 5: comments, diff, templates, plugins --------------------
// Collaboration & ecosystem panels. All data flows through App
// callbacks (bridge in Tauri, DemoCollab in the browser demo);
// grouping/form logic lives in collab.ts and is unit-tested.

export function CommentsPanel(props: {
  comments: ReviewComment[];
  fps: number;
  playhead: number;
  totalFrames: number;
  author: string;
  demo: boolean;
  reviewMode: boolean;
  report: string | null;
  t: Translate;
  onAuthorChange: (author: string) => void;
  onJump: (frame: number) => void;
  onAdd: (body: string) => void;
  onReply: (id: string, body: string) => void;
  onResolve: (id: string, resolved: boolean) => void;
  onToggleReviewMode: () => void;
  onReviewReport: () => void;
}) {
  const { t } = props;
  const [draft, setDraft] = useState("");
  const [replyDrafts, setReplyDrafts] = useState<Record<string, string>>({});
  const [replyOpen, setReplyOpen] = useState<string | null>(null);
  const { open, resolved } = groupComments(props.comments);

  const renderComment = (comment: ReviewComment) => {
    const jump = commentJumpFrame(comment, props.totalFrames);
    const done = isResolved(comment);
    return (
      <li
        key={comment.id}
        className={done ? "comment-row resolved" : "comment-row"}
      >
        <div className="comment-head">
          <strong>{comment.author}</strong>
          {jump !== null ? (
            <button
              className="mini comment-frame"
              onClick={() => props.onJump(jump)}
              aria-label={`Jump to frame ${jump} (${frameToTimecode(jump, props.fps)})`}
              title={`Jump playhead to frame ${jump}`}
            >
              {frameToTimecode(jump, props.fps)} · {jump}f
            </button>
          ) : (
            <span className="muted">project</span>
          )}
          {comment.entityUid && <span className="muted">{comment.entityUid}</span>}
          {comment.assignee && (
            <span className="comment-assignee">
              {t("assignee")}: {comment.assignee}
            </span>
          )}
          <span className="muted comment-time">
            {new Date(comment.createdAt).toLocaleDateString()}
          </span>
        </div>
        <p className="comment-body">{comment.body}</p>
        {comment.replies.length > 0 && (
          <ul className="plain comment-replies">
            {comment.replies.map((reply, index) => (
              <li key={`${comment.id}-reply-${index}`}>
                <strong>{reply.author}</strong>{" "}
                <span className="muted">
                  {new Date(reply.createdAt).toLocaleDateString()}
                </span>
                <p className="comment-body">{reply.body}</p>
              </li>
            ))}
          </ul>
        )}
        {done && comment.resolvedBy && (
          <p className="muted comment-resolved-by">
            {t("resolvedComments")} · {comment.resolvedBy}
          </p>
        )}
        <div className="comment-actions">
          <button
            className="mini"
            aria-expanded={replyOpen === comment.id}
            aria-label={`${t("reply")} to ${comment.author}`}
            onClick={() =>
              setReplyOpen(replyOpen === comment.id ? null : comment.id)
            }
          >
            {t("reply")}
          </button>
          <button
            className="mini"
            aria-pressed={done}
            aria-label={`${done ? t("reopen") : t("resolve")} comment by ${comment.author}`}
            onClick={() => props.onResolve(comment.id, !done)}
          >
            {done ? t("reopen") : t("resolve")}
          </button>
        </div>
        {replyOpen === comment.id && (
          <div className="comment-reply-form">
            <input
              value={replyDrafts[comment.id] ?? ""}
              placeholder={t("replyPlaceholder")}
              aria-label={`${t("reply")} to ${comment.author}`}
              autoFocus
              onChange={(e) =>
                setReplyDrafts({ ...replyDrafts, [comment.id]: e.target.value })
              }
              onKeyDown={(e) => {
                if (e.key === "Enter" && (replyDrafts[comment.id] ?? "").trim()) {
                  props.onReply(comment.id, replyDrafts[comment.id]);
                  setReplyDrafts({ ...replyDrafts, [comment.id]: "" });
                  setReplyOpen(null);
                }
              }}
            />
            <button
              className="mini"
              disabled={(replyDrafts[comment.id] ?? "").trim() === ""}
              aria-label={`${t("reply")} to ${comment.author}`}
              onClick={() => {
                props.onReply(comment.id, replyDrafts[comment.id] ?? "");
                setReplyDrafts({ ...replyDrafts, [comment.id]: "" });
                setReplyOpen(null);
              }}
            >
              {t("reply")}
            </button>
          </div>
        )}
      </li>
    );
  };

  return (
    <div className="collab-panel comments-panel" aria-label={t("comments")}>
      <div className="keyframe-tools">
        <label>
          {t("author")}
          <input
            className="author-input"
            value={props.author}
            aria-label={t("author")}
            onChange={(e) => props.onAuthorChange(e.target.value)}
          />
        </label>
        <button
          className={props.reviewMode ? "mini active" : "mini"}
          aria-pressed={props.reviewMode}
          aria-label={t("reviewMode")}
          title={`${t("reviewMode")} (R)`}
          onClick={props.onToggleReviewMode}
        >
          {t("reviewMode")}
        </button>
        <button
          className="mini"
          aria-label={t("reviewReport")}
          onClick={props.onReviewReport}
        >
          {t("reviewReport")}
        </button>
        <span className="muted">
          {open.length} {t("openComments")} · {resolved.length}{" "}
          {t("resolvedComments")}
        </span>
      </div>
      {props.demo && <p className="muted collab-demo-note">{t("demoCollabNote")}</p>}
      <div className="comment-add">
        <input
          value={draft}
          placeholder={`${t("commentPlaceholder")} (${frameToTimecode(props.playhead, props.fps)})`}
          aria-label={t("addComment")}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && draft.trim()) {
              props.onAdd(draft);
              setDraft("");
            }
          }}
        />
        <button
          disabled={draft.trim() === ""}
          aria-label={`${t("addComment")} @ ${props.playhead}f`}
          onClick={() => {
            props.onAdd(draft);
            setDraft("");
          }}
        >
          {t("addComment")} @ {props.playhead}f
        </button>
      </div>
      {props.comments.length === 0 && <p className="muted">{t("noComments")}</p>}
      {open.length > 0 && (
        <>
          <h4 className="collab-group-head">
            {t("openComments")} ({open.length})
          </h4>
          <ul className="plain comment-list">{open.map(renderComment)}</ul>
        </>
      )}
      {resolved.length > 0 && (
        <>
          <h4 className="collab-group-head">
            {t("resolvedComments")} ({resolved.length})
          </h4>
          <ul className="plain comment-list">{resolved.map(renderComment)}</ul>
        </>
      )}
      {props.report !== null && (
        <pre className="collab-report" aria-label={t("reviewReport")}>
          {props.report}
        </pre>
      )}
    </div>
  );
}

export function DiffPanel(props: {
  demo: boolean;
  t: Translate;
  onRun: (otherPath: string) => Promise<ProjectDiff>;
}) {
  const { t } = props;
  const [otherPath, setOtherPath] = useState("projects/examples/fox-dialogue-v2");
  const [diff, setDiff] = useState<ProjectDiff | null>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const run = async () => {
    setBusy(true);
    setError("");
    try {
      setDiff(await props.onRun(otherPath));
    } catch (e) {
      setDiff(null);
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="collab-panel diff-panel" aria-label={t("diff")}>
      <div className="comment-add">
        <input
          value={otherPath}
          placeholder={t("diffOtherPath")}
          aria-label={t("diffOtherPath")}
          onChange={(e) => setOtherPath(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && otherPath.trim()) void run();
          }}
        />
        <button
          disabled={busy || otherPath.trim() === ""}
          aria-label={t("runDiff")}
          onClick={() => void run()}
        >
          {busy ? "…" : t("runDiff")}
        </button>
      </div>
      {props.demo && <p className="muted collab-demo-note">{t("demoCollabNote")}</p>}
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
      {diff && (
        <>
          <p className="diff-summary" aria-label="Diff summary">
            <span className="diff-added">
              +{diff.summary.added} {t("diffAdded")}
            </span>{" "}
            <span className="diff-removed">
              −{diff.summary.removed} {t("diffRemoved")}
            </span>{" "}
            <span className="diff-changed">
              ~{diff.summary.changed} {t("diffChanged")}
            </span>
          </p>
          {diff.changes.length === 0 && <p className="muted">{t("diffEmpty")}</p>}
          {groupDiffChanges(diff).map((group) => (
            <div key={group.kind}>
              <h4 className="collab-group-head">
                {group.kind} ({group.changes.length})
              </h4>
              <ul className="plain diff-list">
                {group.changes.map((change, index) => (
                  <li
                    key={`${change.kind}-${change.uid ?? change.name}-${index}`}
                    className={`diff-row diff-${change.change}`}
                  >
                    <span className="diff-symbol" aria-hidden="true">
                      {diffChangeSymbol(change.change)}
                    </span>
                    <span className="diff-name">{change.name}</span>
                    <span className="muted">{change.change}</span>
                    {change.fields && change.fields.length > 0 && (
                      <span className="muted diff-fields">
                        {change.fields.join(", ")}
                      </span>
                    )}
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </>
      )}
    </div>
  );
}

export function TemplatesPanel(props: {
  templates: TemplateInfo[];
  demo: boolean;
  t: Translate;
  onInstantiate: (args: {
    id: string;
    dest: string;
    variables: Record<string, string>;
  }) => Promise<{ path: string }>;
}) {
  const { t } = props;
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [values, setValues] = useState<TemplateFormValues>({});
  const [dest, setDest] = useState("projects/my-film");
  const [message, setMessage] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const selected =
    props.templates.find((template) => template.id === selectedId) ??
    props.templates[0] ??
    null;
  const errors = selected ? validateTemplateForm(selected, values, dest) : [];

  const choose = (template: TemplateInfo) => {
    setSelectedId(template.id);
    setValues(initialTemplateValues(template));
    setMessage("");
    setError("");
  };
  // Prefill variable defaults when the list first arrives.
  useEffect(() => {
    if (selected && selectedId === null) {
      setSelectedId(selected.id);
      setValues(initialTemplateValues(selected));
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [props.templates]);

  const create = async () => {
    if (!selected || errors.length > 0) return;
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const outcome = await props.onInstantiate(
        templateInstantiateArgs(selected, values, dest),
      );
      setMessage(`${t("createFromTemplate")}: ${outcome.path}`);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="collab-panel templates-panel" aria-label={t("templates")}>
      {props.demo && <p className="muted collab-demo-note">{t("demoCollabNote")}</p>}
      <ul className="plain template-list" role="listbox" aria-label={t("templates")}>
        {props.templates.map((template) => (
          <li key={template.id}>
            <button
              role="option"
              aria-selected={selected?.id === template.id}
              className={
                selected?.id === template.id
                  ? "tree template-row selected"
                  : "tree template-row"
              }
              onClick={() => choose(template)}
            >
              <strong>{template.name}</strong>
              <span className="muted">
                {" "}
                · {template.license} · {template.description}
              </span>
            </button>
          </li>
        ))}
        {props.templates.length === 0 && <li className="muted">—</li>}
      </ul>
      {selected && (
        <div className="template-form">
          <h4 className="collab-group-head">
            {t("newFromTemplate")}: {selected.name}
          </h4>
          {selected.variables.map((variable) => (
            <label key={variable.name} className="field">
              <span>{variable.name}</span>
              <input
                value={values[variable.name] ?? ""}
                aria-label={`${variable.name} — ${variable.description}`}
                title={variable.description}
                onChange={(e) =>
                  setValues(setTemplateValue(values, variable.name, e.target.value))
                }
              />
            </label>
          ))}
          <label className="field">
            <span>{t("templateDest")}</span>
            <input
              value={dest}
              aria-label={t("templateDest")}
              onChange={(e) => setDest(e.target.value)}
            />
          </label>
          {errors.length > 0 && (
            <p className="muted template-errors">{errors.join(" ")}</p>
          )}
          <button
            disabled={busy || errors.length > 0}
            aria-label={`${t("createFromTemplate")} (${selected.name})`}
            onClick={() => void create()}
          >
            {busy ? "…" : t("createFromTemplate")}
          </button>
          {message && (
            <p className="ok" role="status">
              {message}
            </p>
          )}
          {error && (
            <p className="error" role="alert">
              {error}
            </p>
          )}
        </div>
      )}
    </div>
  );
}

export function PluginsPanel(props: {
  plugins: PluginInfo[];
  demo: boolean;
  t: Translate;
  onRun: (id: string) => Promise<unknown>;
}) {
  const { t } = props;
  const [output, setOutput] = useState<{ id: string; text: string } | null>(null);
  const [error, setError] = useState("");
  const [busyId, setBusyId] = useState<string | null>(null);
  const run = async (plugin: PluginInfo) => {
    setBusyId(plugin.id);
    setError("");
    try {
      const result = await props.onRun(plugin.id);
      setOutput({ id: plugin.id, text: formatPluginOutput(result) });
    } catch (e) {
      setOutput(null);
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusyId(null);
    }
  };
  return (
    <div className="collab-panel plugins-panel" aria-label={t("plugins")}>
      {props.demo && <p className="muted collab-demo-note">{t("demoCollabNote")}</p>}
      <ul className="plain plugin-list">
        {props.plugins.map((plugin) => (
          <li key={plugin.id} className="plugin-row">
            <div className="plugin-head">
              <strong>{plugin.name}</strong>
              <span className="muted">
                v{plugin.version} · {plugin.enabled ? t("enabled") : t("disabled")}
              </span>
              <button
                className="mini"
                disabled={!plugin.enabled || busyId === plugin.id}
                aria-label={`${t("runPlugin")} ${plugin.name}`}
                onClick={() => void run(plugin)}
              >
                {busyId === plugin.id ? "…" : t("runPlugin")}
              </button>
            </div>
            <p className="muted plugin-caps">
              {t("capabilities")}: {plugin.capabilities.join(", ") || "—"}
            </p>
            {output?.id === plugin.id && (
              <pre className="collab-report" aria-label={t("pluginOutput")}>
                {output.text}
              </pre>
            )}
          </li>
        ))}
        {props.plugins.length === 0 && <li className="muted">—</li>}
      </ul>
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}

// ---- Wave 7: RMScript panel --------------------------------------
// Source editor + Run / Dry-run. Execution is Rust-side
// (EditorSession::run_script via the bridge); App adopts the
// returned session state on a real run and hands back only the
// display result. Errors arrive as the Rust EditorError Display
// string (line/col span included) and render verbatim. In demo
// mode onRun rejects with the labelled demo message — the panel
// never simulates execution.

export function ScriptPanel(props: {
  demo: boolean;
  reviewMode: boolean;
  t: Translate;
  onRun: (source: string, dryRun: boolean) => Promise<ScriptResult>;
}) {
  const { t } = props;
  const [source, setSource] = useState(SAMPLE_SCRIPT);
  const [result, setResult] = useState<ScriptResult | null>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState<"run" | "dry" | null>(null);
  const empty = source.trim() === "";

  const run = async (dryRun: boolean) => {
    if (busy !== null || empty) return;
    setBusy(dryRun ? "dry" : "run");
    setError("");
    try {
      setResult(await props.onRun(source, dryRun));
    } catch (e) {
      setResult(null);
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(null);
    }
  };

  const outputText = result ? formatScriptOutput(result.output) : "";
  return (
    <div className="collab-panel script-panel" aria-label={t("script")}>
      <p className="muted script-hint">{t("scriptHint")}</p>
      {props.demo && <p className="muted collab-demo-note">{t("scriptDemoNote")}</p>}
      {props.reviewMode && (
        <p className="muted collab-demo-note">{t("scriptReviewLocked")}</p>
      )}
      <textarea
        className="script-source"
        value={source}
        rows={8}
        spellCheck={false}
        aria-label={t("scriptSource")}
        onChange={(e) => setSource(e.target.value)}
        onKeyDown={(e) => {
          if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
            e.preventDefault();
            if (!props.reviewMode) void run(false);
          }
        }}
      />
      <div className="script-actions">
        <button
          disabled={busy !== null || empty || props.reviewMode}
          aria-label={t("runScript")}
          onClick={() => void run(false)}
        >
          {busy === "run" ? "…" : t("runScript")}
        </button>
        <button
          disabled={busy !== null || empty}
          aria-label={t("dryRun")}
          onClick={() => void run(true)}
        >
          {busy === "dry" ? "…" : t("dryRun")}
        </button>
        {result && (
          <span className="ok script-edits" role="status">
            {result.dryRun ? t("scriptEditsWouldApply") : t("scriptEditsApplied")}:{" "}
            {result.editsApplied}
          </span>
        )}
      </div>
      {error && (
        <p className="error script-error" role="alert">
          {error}
        </p>
      )}
      {result && result.logs.length > 0 && (
        <>
          <h4 className="collab-group-head">{t("scriptLogs")}</h4>
          <pre className="collab-report" aria-label={t("scriptLogs")}>
            {result.logs.join("\n")}
          </pre>
        </>
      )}
      {result && outputText !== "" && (
        <>
          <h4 className="collab-group-head">{t("scriptOutput")}</h4>
          <pre className="collab-report" aria-label={t("scriptOutput")}>
            {outputText}
          </pre>
        </>
      )}
    </div>
  );
}

// ---- Wave 12: unified animation panel -----------------------------
// Read-mostly surface over the core AnimationSystem: layers and
// their property tracks, the normalized multi-track curve view
// with tangent handles, state machine graphs, parameter values
// at the playhead, shots and events. Editing goes through core
// session/MCP edits; this panel selects which tracks the curve
// view shows. Pure math lives in animation.ts.

const ANIM_TRACK_COLORS = [
  "#ffd240",
  "#7ee2a0",
  "#6db3ff",
  "#ff7a7a",
  "#c792ff",
  "#ffb35c",
  "#5ce1e6",
  "#f78fb3",
];

/**
 * Normalized multi-track curve view: each track's first numeric
 * component is scaled to its own key range so tracks with very
 * different magnitudes (position vs fov) stay readable together.
 * Tangent handles render for Cubic/Bezier keys; the legend names
 * each track's pre/post infinity modes and playhead value.
 */
export function UnifiedCurveView(props: {
  tracks: AnimTrack[];
  durationSec: number;
  playheadTime: number;
  height?: number;
}) {
  const [width, setWidth] = useState(440);
  const wrapRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = wrapRef.current;
    if (!el) return;
    const measure = () => setWidth(Math.max(240, el.clientWidth - 4));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  const height = props.height ?? 116;
  const view: CurveView = {
    ...fitCurveView(props.tracks, width, height, {
      durationSec: props.durationSec,
    }),
    valueMin: 0,
    valueMax: 1,
  };
  const shown = props.tracks.filter((track) => track.keys.length > 0);
  return (
    <div>
      <div ref={wrapRef} className="curve-wrap">
        <svg
          width={width}
          height={height}
          className="curve-svg"
          role="img"
          aria-label={`Unified animation curves, ${shown.length} tracks`}
        >
          {[0.25, 0.5, 0.75].map((f) => (
            <line
              key={f}
              x1={0}
              x2={width}
              y1={height * f}
              y2={height * f}
              className="curve-grid"
            />
          ))}
          <line
            x1={curveTimeToX(view, props.playheadTime)}
            x2={curveTimeToX(view, props.playheadTime)}
            y1={0}
            y2={height}
            className="curve-playhead"
          />
          {shown.map((track, trackIndex) => {
            const color = ANIM_TRACK_COLORS[trackIndex % ANIM_TRACK_COLORS.length];
            const range = animValueRange([track], 0);
            const yFor = (value: number) =>
              curveValueToY(view, normalizeValue(value, range));
            const points = sampleAnimTrack(track, 0, view.timeEnd, 160, 0)
              .map(
                (p) =>
                  `${curveTimeToX(view, p.time).toFixed(1)},${yFor(p.value).toFixed(1)}`,
              )
              .join(" ");
            return (
              <g key={`${track.id}-${trackIndex}`} opacity={track.muted ? 0.35 : 1}>
                <polyline
                  fill="none"
                  stroke={color}
                  strokeWidth={1.8}
                  points={points}
                />
                {track.keys.map((key, keyIndex) => {
                  const value = valueComponents(key.value)[0] ?? 0;
                  const cx = curveTimeToX(view, key.time);
                  const cy = yFor(value);
                  const showHandles =
                    key.interpolation === "Cubic" || key.interpolation === "Bezier";
                  return (
                    <g key={`${key.id}-${keyIndex}`}>
                      {showHandles && key.in_handle_time > 0 && (
                        <>
                          <line
                            x1={cx}
                            y1={cy}
                            x2={curveTimeToX(view, key.time - key.in_handle_time)}
                            y2={yFor(value - (key.in_handle[0] ?? 0))}
                            stroke={color}
                            strokeWidth={1}
                            opacity={0.65}
                          />
                          <circle
                            cx={curveTimeToX(view, key.time - key.in_handle_time)}
                            cy={yFor(value - (key.in_handle[0] ?? 0))}
                            r={2.6}
                            fill="none"
                            stroke={color}
                            strokeWidth={1.2}
                          />
                        </>
                      )}
                      {showHandles && key.out_handle_time > 0 && (
                        <>
                          <line
                            x1={cx}
                            y1={cy}
                            x2={curveTimeToX(view, key.time + key.out_handle_time)}
                            y2={yFor(value + (key.out_handle[0] ?? 0))}
                            stroke={color}
                            strokeWidth={1}
                            opacity={0.65}
                          />
                          <circle
                            cx={curveTimeToX(view, key.time + key.out_handle_time)}
                            cy={yFor(value + (key.out_handle[0] ?? 0))}
                            r={2.6}
                            fill="none"
                            stroke={color}
                            strokeWidth={1.2}
                          />
                        </>
                      )}
                      <circle cx={cx} cy={cy} r={3.6} fill={color} className="curve-key">
                        <title>
                          {track.name} · {key.time.toFixed(2)}s · {value.toFixed(3)} ·{" "}
                          {key.interpolation} / {key.tangent_mode}
                        </title>
                      </circle>
                    </g>
                  );
                })}
              </g>
            );
          })}
        </svg>
        {shown.length === 0 && <p className="muted curve-empty">No tracks selected.</p>}
      </div>
      <ul className="plain anim-curve-legend">
        {shown.map((track, trackIndex) => {
          const atPlayhead = evaluateAnimTrackComponent(
            track,
            props.playheadTime,
            0,
          );
          return (
            <li key={`${track.id}-${trackIndex}`}>
              <i
                style={{
                  background:
                    ANIM_TRACK_COLORS[trackIndex % ANIM_TRACK_COLORS.length],
                }}
              />
              <span className="anim-track-name">{track.name}</span>
              <span className="muted">
                {track.target} · ∞ {track.pre_infinity} → {track.post_infinity}
                {atPlayhead !== null && <> · {atPlayhead.toFixed(3)}</>}
              </span>
            </li>
          );
        })}
      </ul>
    </div>
  );
}

const STATE_NODE_W = 118;
const STATE_NODE_H = 42;

export function AnimationPanel(props: {
  /** Selected scene as a Project view. */
  project: Project;
  fps: number;
  /** Scene-local playhead frame. */
  playheadLocal: number;
  sceneDurationFrames: number;
  t: Translate;
}) {
  const { t } = props;
  const system = normalizeAnimationSystem(props.project.animation);
  const flatTracks = useMemo(() => flattenLayerTracks(system), [system]);
  // null = every track shown in the curve view.
  const [selectedIds, setSelectedIds] = useState<string[] | null>(null);
  const shownTracks = flatTracks
    .map((entry) => entry.track)
    .filter((track) => selectedIds === null || selectedIds.includes(track.id));
  const toggleTrack = (trackId: string) => {
    const current = selectedIds ?? flatTracks.map((entry) => entry.track.id);
    setSelectedIds(
      current.includes(trackId)
        ? current.filter((id) => id !== trackId)
        : [...current, trackId],
    );
  };
  const activeShot = activeShotAtFrame(system.shots, props.playheadLocal);
  const durationSec = Math.max(
    0.1,
    frameToTime(props.sceneDurationFrames, props.fps),
  );

  if (!hasAnimationData(system)) {
    return (
      <div className="collab-panel anim-panel" aria-label={t("animation")}>
        <p className="muted">{t("noAnimation")}</p>
      </div>
    );
  }

  return (
    <div className="collab-panel anim-panel" aria-label={t("animation")}>
      <p className="muted anim-summary">
        {system.layers.length} {t("layers").toLowerCase()} · {flatTracks.length}{" "}
        tracks · {system.clips.length} {t("clips").toLowerCase()} ·{" "}
        {system.strips.length} {t("strips").toLowerCase()} ·{" "}
        {system.state_machines.length} {t("stateMachine").toLowerCase()} ·{" "}
        {system.parameters.length} {t("parameters").toLowerCase()} ·{" "}
        {system.shots.length} {t("shots").toLowerCase()} · {system.events.length}{" "}
        {t("animEvents").toLowerCase()}
        {system.constraints.length > 0 && <> · {system.constraints.length} constraints</>}
        {system.drivers.length > 0 && <> · {system.drivers.length} drivers</>}
        {system.procedural.length > 0 && <> · {system.procedural.length} procedural</>}
        {system.sequences.length > 0 && <> · {system.sequences.length} sequences</>}
        {system.curve_assets.length > 0 && (
          <> · {system.curve_assets.length} {t("curveAssets").toLowerCase()}</>
        )}
      </p>

      <h4 className="collab-group-head">{t("layers")}</h4>
      {system.layers.map((layer, layerIndex) => (
        <div key={`${layer.id}-${layerIndex}`} className="anim-layer">
          <div className="anim-row">
            <strong>{layer.name}</strong>
            <span className="comment-assignee">{layer.mode}</span>
            <span className="muted">w {layer.weight.toFixed(2)}</span>
            {layer.muted && <span className="comment-assignee">{t("muted")}</span>}
            {layer.solo && <span className="comment-assignee">{t("solo")}</span>}
            {layer.mask.length > 0 && (
              <span className="muted">mask {layer.mask.join(", ")}</span>
            )}
          </div>
          {layer.tracks.map((track, trackIndex) => (
            <label key={`${track.id}-${trackIndex}`} className="anim-row anim-track-row">
              <input
                type="checkbox"
                checked={shownTracks.some((shown) => shown.id === track.id)}
                aria-label={`Show ${track.name} curve`}
                onChange={() => toggleTrack(track.id)}
              />
              <span className="anim-track-name">{track.name}</span>
              <span className="muted">
                {track.target} · {track.keys.length} keys · ∞ {track.pre_infinity} →{" "}
                {track.post_infinity}
                {track.muted && <> · {t("muted")}</>}
              </span>
            </label>
          ))}
        </div>
      ))}

      <h4 className="collab-group-head">{t("unifiedCurves")}</h4>
      <UnifiedCurveView
        tracks={shownTracks}
        durationSec={durationSec}
        playheadTime={frameToTime(props.playheadLocal, props.fps)}
      />

      {system.state_machines.map((machine, machineIndex) => {
        const graph = stateMachineGraph(machine);
        const nodeById = new Map(graph.nodes.map((node) => [node.id, node]));
        const viewBox = `${graph.bounds.minX - 8} ${graph.bounds.minY - 8} ${
          graph.bounds.width + STATE_NODE_W + 16
        } ${graph.bounds.height + STATE_NODE_H + 16}`;
        return (
          <div key={`${machine.id}-${machineIndex}`}>
            <h4 className="collab-group-head">
              {t("stateMachine")} · {machine.name}
              {machine.character && <> · {machine.character}</>}
            </h4>
            <svg
              className="anim-graph"
              viewBox={viewBox}
              role="img"
              aria-label={`${machine.name} state machine, ${graph.nodes.length} states, ${graph.edges.length} transitions`}
            >
              <defs>
                <marker
                  id={`anim-arrow-${machine.id}`}
                  viewBox="0 0 10 10"
                  refX={9}
                  refY={5}
                  markerWidth={6}
                  markerHeight={6}
                  orient="auto-start-reverse"
                >
                  <path d="M 0 0 L 10 5 L 0 10 z" fill="#7e93b1" />
                </marker>
              </defs>
              {graph.edges.map((edge) => {
                const to = nodeById.get(edge.to);
                if (!to) return null;
                const from =
                  edge.from === null
                    ? graph.anyState
                      ? { x: graph.anyState.x, y: graph.anyState.y }
                      : null
                    : nodeById.get(edge.from);
                if (!from) return null;
                const forward = to.x >= from.x;
                const x1 = forward ? from.x + STATE_NODE_W : from.x;
                const y1 = from.y + STATE_NODE_H / 2;
                const x2 = forward ? to.x : to.x + STATE_NODE_W;
                const y2 = to.y + STATE_NODE_H / 2;
                const bend = forward ? 0 : -44;
                const midX = (x1 + x2) / 2;
                const midY = (y1 + y2) / 2 + bend / 2;
                return (
                  <g key={edge.id}>
                    <path
                      d={`M ${x1} ${y1} Q ${midX} ${midY + bend / 2} ${x2} ${y2}`}
                      fill="none"
                      stroke={edge.isAnyState ? "#ffb35c" : "#5b7295"}
                      strokeWidth={1.4}
                      strokeDasharray={edge.isAnyState ? "4 3" : undefined}
                      markerEnd={`url(#anim-arrow-${machine.id})`}
                    >
                      <title>
                        {edge.from === null
                          ? t("anyState")
                          : (nodeById.get(edge.from)?.name ?? edge.from)}{" "}
                        → {to.name}: {edge.label}
                      </title>
                    </path>
                    <text x={midX} y={midY - 3} className="anim-edge-label">
                      {edge.label}
                    </text>
                  </g>
                );
              })}
              {graph.anyState && (
                <g>
                  <rect
                    x={graph.anyState.x}
                    y={graph.anyState.y}
                    width={STATE_NODE_W}
                    height={STATE_NODE_H}
                    rx={8}
                    className="anim-node anim-node-any"
                  />
                  <text
                    x={graph.anyState.x + STATE_NODE_W / 2}
                    y={graph.anyState.y + STATE_NODE_H / 2 + 4}
                    className="anim-node-name"
                  >
                    {t("anyState")}
                  </text>
                </g>
              )}
              {graph.nodes.map((node) => (
                <g key={node.id}>
                  <rect
                    x={node.x}
                    y={node.y}
                    width={STATE_NODE_W}
                    height={STATE_NODE_H}
                    rx={8}
                    className={
                      node.isEntry ? "anim-node anim-node-entry" : "anim-node"
                    }
                  />
                  <text
                    x={node.x + STATE_NODE_W / 2}
                    y={node.y + 18}
                    className="anim-node-name"
                  >
                    {node.name}
                    {node.isEntry && ` · ${t("entry")}`}
                  </text>
                  {node.clip && (
                    <text
                      x={node.x + STATE_NODE_W / 2}
                      y={node.y + 33}
                      className="anim-node-clip"
                    >
                      {node.clip}
                    </text>
                  )}
                </g>
              ))}
            </svg>
            {machine.states
              .filter((state) => state.blend_tree !== null)
              .map((state) => {
                const tree = state.blend_tree as NonNullable<typeof state.blend_tree>;
                const parameter = system.parameters.find(
                  (p) => p.name === tree.parameter,
                );
                const value = parameter
                  ? parameterValueAtFrame(parameter, props.playheadLocal)
                  : 0;
                const weights = blendTreeWeights(tree, value);
                return (
                  <p key={state.id} className="muted anim-blend">
                    {state.name} blend · {tree.parameter} {value.toFixed(2)} ·{" "}
                    {weights
                      .map((w) => `${w.clip} ${Math.round(w.weight * 100)}%`)
                      .join(" / ")}
                  </p>
                );
              })}
          </div>
        );
      })}

      {system.parameters.length > 0 && (
        <>
          <h4 className="collab-group-head">
            {t("parameters")} @ {props.playheadLocal}f
          </h4>
          {system.parameters.map((parameter) => {
            const value = parameterValueAtFrame(parameter, props.playheadLocal);
            const shown =
              parameter.kind === "Bool"
                ? value >= 0.5
                  ? "true"
                  : "false"
                : parameter.kind === "Trigger"
                  ? value >= 0.5
                    ? "triggered"
                    : "—"
                  : value.toFixed(2);
            return (
              <div key={parameter.name} className="anim-row">
                <span className="anim-track-name">{parameter.name}</span>
                <span className="comment-assignee">{parameter.kind}</span>
                <strong>{shown}</strong>
                <span className="muted">
                  {parameter.keys.length} keys
                  {parameter.trigger_frames.length > 0 &&
                    ` · triggers ${parameter.trigger_frames.join(", ")}`}
                </span>
              </div>
            );
          })}
        </>
      )}

      {system.shots.length > 0 && (
        <>
          <h4 className="collab-group-head">{t("shots")}</h4>
          {system.shots.map((shot, shotIndex) => (
            <div
              key={`${shot.id}-${shotIndex}`}
              className={
                activeShot?.id === shot.id ? "anim-row anim-shot-active" : "anim-row"
              }
            >
              <span className="anim-track-name">{shot.name}</span>
              <span className="muted">
                {shot.start_frame}–{shot.end_frame}f · {shot.camera} ·{" "}
                {shot.transition}
                {shot.transition_frames > 0 && ` ${shot.transition_frames}f`}
              </span>
              {activeShot?.id === shot.id && (
                <span className="comment-assignee">{t("active")}</span>
              )}
            </div>
          ))}
        </>
      )}

      {system.clips.length > 0 && (
        <>
          <h4 className="collab-group-head">{t("clips")}</h4>
          {system.clips.map((clip, clipIndex) => (
            <div key={`${clip.id}-${clipIndex}`} className="anim-row">
              <span className="anim-track-name">{clip.name}</span>
              <span className="muted">
                {clip.owner} · {clip.start_frame}–{clip.end_frame}f · {clip.loop_mode}
                {clip.tracks.length > 0 && ` · ${clip.tracks.length} tracks`}
                {clip.events.length > 0 && ` · ${clip.events.length} events`}
              </span>
            </div>
          ))}
        </>
      )}

      {system.events.length > 0 && (
        <>
          <h4 className="collab-group-head">{t("animEvents")}</h4>
          {[...system.events]
            .sort((a, b) => a.frame - b.frame)
            .map((event, eventIndex) => (
              <div key={`${event.id}-${eventIndex}`} className="anim-row">
                <span className="muted anim-event-frame">{event.frame}f</span>
                <span className="comment-assignee">{event.kind}</span>
                <span className="anim-track-name">{event.name}</span>
                {event.payload && <span className="muted">{event.payload}</span>}
              </div>
            ))}
        </>
      )}

      {system.curve_assets.length > 0 && (
        <>
          <h4 className="collab-group-head">{t("curveAssets")}</h4>
          {system.curve_assets.map((asset, assetIndex) => (
            <div key={`${asset.id}-${assetIndex}`} className="anim-row">
              <span className="anim-track-name">{asset.name}</span>
              <span className="muted">
                cubic-bezier({asset.easing.map((v) => v.toFixed(2)).join(", ")})
              </span>
            </div>
          ))}
        </>
      )}
    </div>
  );
}

// ---- Wave 13: rig panel --------------------------------------
// Bone tree with search + roles + joint limits, IK chains with
// live target/weight at the playhead, pose library blends,
// sockets/constraints/facial channels, skinning mode and the
// weight-view toggle (local inspector state; the authored
// weight_view_bone in the project drives renders).
export function RigPanel(props: {
  project: Project;
  playheadLocal: number;
  t: Translate;
}) {
  const { t } = props;
  const rigs = (props.project.rigs ?? []).map((rig) => normalizeRig(rig));
  const [rigIndex, setRigIndex] = useState(0);
  const [query, setQuery] = useState("");
  const [selectedBone, setSelectedBone] = useState<string | null>(null);
  const [weightView, setWeightView] = useState(false);
  const rig = rigs[Math.min(rigIndex, Math.max(0, rigs.length - 1))];
  const rows = useMemo(
    () => (rig ? filterBones(boneTreeRows(rig), query) : []),
    [rig, query],
  );
  if (!rig) {
    return (
      <div className="collab-panel anim-panel">
        <p className="muted">{t("noRigs")}</p>
      </div>
    );
  }
  const summary = rigSummary(rig);
  const frame = props.playheadLocal;
  const selected = rig.bones.find((bone) => bone.id === selectedBone);
  return (
    <div className="collab-panel anim-panel rig-panel">
      <div className="anim-row">
        <select
          aria-label={t("rig")}
          value={Math.min(rigIndex, rigs.length - 1)}
          onChange={(event) => setRigIndex(Number(event.target.value))}
        >
          {rigs.map((entry, index) => (
            <option key={entry.id} value={index}>
              {entry.name || entry.id}
            </option>
          ))}
        </select>
        <span className="muted">
          {rig.profile} · {rig.character ?? "—"} · {summary.bones} bones · depth{" "}
          {summary.maxDepth} · {summary.mappedRoles} roles · {rig.skinning_mode}
        </span>
        <label className="rig-weight-toggle">
          <input
            type="checkbox"
            checked={weightView}
            onChange={(event) => setWeightView(event.target.checked)}
          />
          {t("weightView")}
          {rig.weight_view_bone ? ` (${rig.weight_view_bone})` : ""}
        </label>
        <span className="rig-weight-ramp" aria-hidden="true">
          {[0, 0.25, 0.5, 0.75, 1].map((w) => (
            <i key={w} style={{ background: weightColorCss(w) }} />
          ))}
        </span>
      </div>

      <h4 className="collab-group-head">{t("boneTree")}</h4>
      <input
        className="rig-search"
        placeholder={t("searchBones")}
        value={query}
        onChange={(event) => setQuery(event.target.value)}
      />
      <div className="rig-bone-tree">
        {rows.map((row) => {
          const role = row.bone.role || detectRole(row.bone.name);
          return (
            <div
              key={row.bone.id}
              className={
                selectedBone === row.bone.id
                  ? "anim-row rig-bone-row rig-bone-selected"
                  : "anim-row rig-bone-row"
              }
              style={{ paddingLeft: 6 + row.depth * 14 }}
              onClick={() => setSelectedBone(row.bone.id)}
            >
              <span className="anim-track-name">{row.bone.name}</span>
              {role && <span className="comment-assignee">{role}</span>}
              {row.bone.limits?.enabled && (
                <span className="muted">
                  {t("jointLimits")} x[{row.bone.limits.min_deg[0]}..{row.bone.limits.max_deg[0]}]
                  {" "}stiff {row.bone.limits.stiffness}
                </span>
              )}
              <span className="muted">{row.bone.rotation_order}</span>
            </div>
          );
        })}
      </div>
      {selected && (
        <p className="muted anim-summary">
          {selected.id} · parent {selected.parent ?? "—"} · length{" "}
          {selected.length.toFixed(2)} · bind [
          {selected.bind_translation.map((v) => v.toFixed(1)).join(", ")}]
        </p>
      )}

      {(rig.ik_chains ?? []).length > 0 && (
        <>
          <h4 className="collab-group-head">{t("ikChains")} · frame {frame}</h4>
          {(rig.ik_chains ?? []).map((chain) => {
            const target = ikTargetAt(chain, frame);
            return (
              <div key={chain.id} className="anim-row">
                <span className="anim-track-name">{chain.id}</span>
                <span className="comment-assignee">{chain.kind}</span>
                <span className="muted">
                  {chain.bones.join(" → ")} · target [
                  {target.map((v) => v.toFixed(0)).join(", ")}] · w{" "}
                  {ikWeightAt(chain, frame).toFixed(2)}
                  {chain.pole ? ` · pole [${chain.pole.join(", ")}]` : ""}
                  {chain.ground_height != null
                    ? ` · ground ${chain.ground_height}`
                    : ""}
                  {chain.grip_pose ? ` · grip ${chain.grip_pose}` : ""}
                </span>
              </div>
            );
          })}
        </>
      )}

      {(rig.poses ?? []).length > 0 && (
        <>
          <h4 className="collab-group-head">{t("poseLibrary")}</h4>
          {(rig.poses ?? []).map((pose) => (
            <div key={pose.id} className="anim-row">
              <span className="anim-track-name">{pose.name || pose.id}</span>
              <span className="muted">{pose.bones.length} bones</span>
            </div>
          ))}
          {(rig.pose_blends ?? []).map((blend) => (
            <div key={blend.id} className="anim-row">
              <span className="comment-assignee">{blend.mode}</span>
              <span className="muted">
                {blend.pose} @{blend.start_frame}f +{blend.duration_frames}f · w{" "}
                {poseBlendWeightAt(blend, frame).toFixed(2)}
              </span>
            </div>
          ))}
        </>
      )}

      {(rig.sockets ?? []).length > 0 && (
        <>
          <h4 className="collab-group-head">{t("sockets")}</h4>
          {(rig.sockets ?? []).map((socket) => (
            <div key={socket.id} className="anim-row">
              <span className="anim-track-name">{socket.id}</span>
              <span className="muted">
                {socket.kind} on {socket.bone}
                {socket.target ? ` → ${socket.target}` : ""}
              </span>
            </div>
          ))}
        </>
      )}

      {(rig.facial_channels ?? []).length > 0 && (
        <>
          <h4 className="collab-group-head">{t("facialChannels")}</h4>
          {(rig.facial_channels ?? []).map((channel) => (
            <div key={channel.name} className="anim-row">
              <span className="anim-track-name">{channel.name}</span>
              <span className="muted">
                {channel.kind} · {facialValueAt(channel, frame).toFixed(2)}
                {channel.morph_target ? ` · morph ${channel.morph_target}` : ""}
                {channel.bone ? ` · bone ${channel.bone}` : ""}
              </span>
            </div>
          ))}
        </>
      )}

      {((rig.constraints ?? []).length > 0 ||
        (rig.spring_bones ?? []).length > 0) && (
        <p className="muted anim-summary">
          {(rig.constraints ?? []).map(
            (constraint) =>
              `${constraint.kind} ${constraint.bone} w${constraint.weight} #${constraint.order}`,
          ).join(" · ")}
          {(rig.spring_bones ?? []).length > 0 &&
            ` · spring: ${(rig.spring_bones ?? []).map((spring) => spring.bone).join(", ")}`}
        </p>
      )}
    </div>
  );
}

// ---- Wave 14: character acting panel ---------------------------
// Profile picker + locomotion/blend-space/facial/lip-sync/eye
// readouts at the playhead, then gesture/prop/crowd/clip-library/
// beat lists. Facial sliders are a local preview only: there is
// no setActingSystem edit in the bridge yet (no setRig precedent
// either), so moves are labelled as unsaved instead of silently
// pretending to edit the project.

export function CharacterPanel(props: {
  /** Selected scene as a Project view (scenes pass through). */
  project: Project;
  /** Scene-local playhead frame. */
  playheadLocal: number;
  /** Selected scene index, for scene-level acting data. */
  sceneIndex?: number;
  selection?: Selection;
  t: Translate;
}) {
  const { t } = props;
  const frame = props.playheadLocal;
  const system = actingSystemForProject(props.project, props.sceneIndex);
  const summary = characterSummary(props.project, props.sceneIndex);
  const [manualIndex, setManualIndex] = useState<number | null>(null);
  // Facial slider preview values, keyed per profile + channel so
  // switching profiles reseeds from that profile's defaults.
  const [facialPreview, setFacialPreview] = useState<Record<string, number>>(
    {},
  );
  const selection = props.selection;
  const selectedIndex =
    selection?.kind === "character"
      ? system.profiles.findIndex(
          (profile) => profile.character === selection.id,
        )
      : -1;
  const profileIndex = Math.min(
    manualIndex ?? (selectedIndex >= 0 ? selectedIndex : 0),
    Math.max(0, system.profiles.length - 1),
  );
  const profile = system.profiles[profileIndex];

  if (!hasActingData(system)) {
    return (
      <div className="collab-panel anim-panel" aria-label={t("characterActing")}>
        <p className="muted">{t("noActing")}</p>
      </div>
    );
  }

  const loco = profile ? locomotionAt(profile, frame) : null;
  const blendSamples = profile?.blend_space?.samples ?? [];
  const blendPoint = profile ? blendSpacePoint(profile, frame) : { x: 0, y: 0 };
  const blendWeights = blendSpaceWeights(blendSamples, blendPoint.x, blendPoint.y);
  const sliderRows = profile ? facialSliderRows(profile) : [];
  const dialogue = profile
    ? dialogueAtFrame(props.project.dialogue, profile.character, frame)
    : null;
  const lipSync = profile?.facial?.lip_sync;
  const shape = dialogue
    ? visemeAt(
        dialogue.line.text,
        dialogue.progress,
        dialogue.line.language || lipSync?.language,
      )
    : null;
  const jaw = shape ? Math.min(1, shape.jaw * (lipSync?.jaw_scale ?? 1)) : 0;
  const eye = profile?.eye ?? {};
  const blink = blinkAt(
    frame,
    eye.blink_interval_frames ?? 0,
    eye.blink_duration_frames ?? 0,
  );
  const saccade = saccadeAt(
    frame,
    eye.saccade_seed ?? 0,
    eye.saccade_amplitude_deg ?? 0,
  );
  // Blend-space SVG bounds: samples plus the current point.
  const blendXs = [...blendSamples.map((s) => s.x ?? s.speed ?? 0), blendPoint.x];
  const blendYs = [
    ...blendSamples.map((s) => s.y ?? s.direction ?? 0),
    blendPoint.y,
  ];
  const blendMinX = Math.min(...blendXs, 0) - 0.4;
  const blendMaxX = Math.max(...blendXs, 1) + 0.4;
  const blendMinY = Math.min(...blendYs, -1) - 0.4;
  const blendMaxY = Math.max(...blendYs, 1) + 0.4;
  const blendSvgX = (x: number) =>
    8 + ((x - blendMinX) / Math.max(0.001, blendMaxX - blendMinX)) * 184;
  const blendSvgY = (y: number) =>
    92 - ((y - blendMinY) / Math.max(0.001, blendMaxY - blendMinY)) * 84;

  return (
    <div className="collab-panel anim-panel character-panel" aria-label={t("characterActing")}>
      <div className="anim-row">
        {system.profiles.length > 0 && (
          <select
            aria-label={t("profiles")}
            value={profileIndex}
            onChange={(event) => setManualIndex(Number(event.target.value))}
          >
            {system.profiles.map((entry, index) => (
              <option key={entry.id} value={index}>
                {entry.character} · {entry.id}
              </option>
            ))}
          </select>
        )}
        <span className="muted">
          {summary.profiles} {t("profiles").toLowerCase()} · {summary.crowdMembers}{" "}
          {t("crowd").toLowerCase()} · {summary.clipLibrary}{" "}
          {t("clipLibrary").toLowerCase()} · {summary.actingBeats}{" "}
          {t("actingBeats").toLowerCase()} · {summary.gestures}{" "}
          {t("gestures").toLowerCase()} · {summary.props} {t("props").toLowerCase()}{" "}
          · frame {frame}
        </span>
      </div>

      {profile && loco && (
        <>
          <h4 className="collab-group-head">
            {t("locomotion")} · {profile.character}
            {profile.rig ? ` · rig ${profile.rig}` : ""}
          </h4>
          <div className="anim-row">
            <span className="anim-track-name">{loco.clip || "—"}</span>
            <span className="muted">
              {profile.locomotion?.idle_clip ?? "—"} /{" "}
              {profile.locomotion?.walk_clip ?? "—"} /{" "}
              {profile.locomotion?.run_clip ?? "—"}
              {profile.locomotion?.turn_clip
                ? ` · turn ${profile.locomotion.turn_clip}`
                : ""}
              {profile.locomotion?.stop_clip
                ? ` · stop ${profile.locomotion.stop_clip}`
                : ""}{" "}
              · {t("speed")} {loco.speed.toFixed(2)} · dir{" "}
              {loco.direction.toFixed(2)} · emotion {loco.emotion.toFixed(2)} ·
              intensity {loco.intensity.toFixed(2)} ·{" "}
              {profile.locomotion?.root_motion ?? "InPlace"}
              {profile.locomotion?.foot_planting ? " · foot planting" : ""}
            </span>
          </div>

          {blendSamples.length > 0 && (
            <>
              <h4 className="collab-group-head">
                {t("blendSpace")} · {profile.blend_space?.id} · x{" "}
                {blendPoint.x.toFixed(2)} y {blendPoint.y.toFixed(2)}
              </h4>
              <div className="anim-row">
                <svg
                  width={200}
                  height={100}
                  role="img"
                  aria-label={`${t("blendSpace")} ${profile.blend_space?.id ?? ""}`}
                >
                  <rect x={0} y={0} width={200} height={100} fill="rgba(120,170,255,0.06)" />
                  <line
                    x1={blendSvgX(0)}
                    y1={0}
                    x2={blendSvgX(0)}
                    y2={100}
                    stroke="rgba(143,163,189,0.4)"
                  />
                  <line
                    x1={0}
                    y1={blendSvgY(0)}
                    x2={200}
                    y2={blendSvgY(0)}
                    stroke="rgba(143,163,189,0.4)"
                  />
                  {blendSamples.map((sample, index) => (
                    <g key={sample.id}>
                      <circle
                        cx={blendSvgX(sample.x ?? sample.speed ?? 0)}
                        cy={blendSvgY(sample.y ?? sample.direction ?? 0)}
                        r={3 + (blendWeights[index]?.weight ?? 0) * 5}
                        fill="rgba(120,170,255,0.85)"
                      />
                      <text
                        x={blendSvgX(sample.x ?? sample.speed ?? 0) + 6}
                        y={blendSvgY(sample.y ?? sample.direction ?? 0) + 3}
                        fontSize={9}
                        fill="#8fa3bd"
                      >
                        {sample.clip}
                      </text>
                    </g>
                  ))}
                  <circle
                    cx={blendSvgX(blendPoint.x)}
                    cy={blendSvgY(blendPoint.y)}
                    r={4}
                    fill="none"
                    stroke="#ffd240"
                    strokeWidth={2}
                  />
                </svg>
                <span className="muted">
                  {blendWeights
                    .map((w) => `${w.clip} ${w.weight.toFixed(2)}`)
                    .join(" · ")}
                </span>
              </div>
            </>
          )}

          {sliderRows.length > 0 && (
            <>
              <h4 className="collab-group-head">{t("facialPreview")}</h4>
              <p className="muted anim-summary">{t("facialPreviewNote")}</p>
              {sliderRows.map((row) => {
                const key = `${profile.id}:${row.name}`;
                const value = facialPreview[key] ?? row.defaultValue;
                return (
                  <label key={row.name} className="anim-row">
                    <span className="anim-track-name">{row.name}</span>
                    <input
                      type="range"
                      aria-label={row.name}
                      min={row.min}
                      max={row.max}
                      step={row.step}
                      value={value}
                      onChange={(event) =>
                        setFacialPreview((prev) => ({
                          ...prev,
                          [key]: Number(event.target.value),
                        }))
                      }
                    />
                    <span className="muted">
                      {value.toFixed(2)}
                      {row.kind ? ` · ${row.kind}` : ""}
                      {row.morphTarget ? ` · morph ${row.morphTarget}` : ""}
                      {row.bone ? ` · bone ${row.bone}` : ""}
                    </span>
                  </label>
                );
              })}
              {(profile.facial?.expression_presets ?? []).length > 0 && (
                <p className="muted anim-summary">
                  {(profile.facial?.expression_presets ?? [])
                    .map(
                      (preset) =>
                        `${preset.name || preset.id}: ${(preset.values ?? [])
                          .map((v) => `${v.name} ${v.value}`)
                          .join(", ")}`,
                    )
                    .join(" · ")}
                </p>
              )}
            </>
          )}

          <h4 className="collab-group-head">
            {t("lipSync")}
            {lipSync?.enabled
              ? ` · ${lipSync.source ?? ""} ${lipSync.language ?? ""}`
              : ""}
          </h4>
          {dialogue && shape ? (
            <div className="anim-row">
              <span className="anim-track-name">{dialogue.line.text}</span>
              <span className="comment-assignee">
                {t("viseme")} {shape.viseme}
              </span>
              <span
                aria-hidden="true"
                style={{
                  display: "inline-block",
                  width: 80,
                  height: 8,
                  background: "rgba(120,170,255,0.15)",
                }}
              >
                <i
                  style={{
                    display: "block",
                    width: `${Math.round(jaw * 100)}%`,
                    height: "100%",
                    background: "#ffd240",
                  }}
                />
              </span>
              <span className="muted">
                {t("jaw")} {jaw.toFixed(2)} ·{" "}
                {Math.round(dialogue.progress * 100)}%
                {profile.dialogue?.auto_visemes ? " · auto visemes" : ""}
                {profile.dialogue?.auto_gestures ? " · auto gestures" : ""}
              </span>
            </div>
          ) : (
            <p className="muted anim-summary">{t("noDialogueAtFrame")}</p>
          )}

          <h4 className="collab-group-head">{t("eyeBlink")}</h4>
          <div className="anim-row">
            <span className="muted">
              {eye.look_at_camera
                ? t("lookAtCamera")
                : eye.look_target
                  ? `→ ${eye.look_target}`
                  : "—"}{" "}
              · head {(eye.head_weight ?? 0).toFixed(2)} · eye{" "}
              {(eye.eye_weight ?? 0).toFixed(2)} · {t("blink")}{" "}
              {blink.toFixed(2)} · saccade {saccade.x.toFixed(1)}°,{" "}
              {saccade.y.toFixed(1)}°
            </span>
            <span
              aria-hidden="true"
              style={{
                display: "inline-block",
                width: 80,
                height: 8,
                background: "rgba(120,170,255,0.15)",
              }}
            >
              <i
                style={{
                  display: "block",
                  width: `${Math.round(blink * 100)}%`,
                  height: "100%",
                  background: "#78aaff",
                }}
              />
            </span>
          </div>

          {(profile.gestures ?? []).length > 0 && (
            <>
              <h4 className="collab-group-head">{t("gestures")}</h4>
              {(profile.gestures ?? []).map((gesture) => (
                <div key={gesture.id} className="anim-row">
                  <span className="anim-track-name">{gesture.kind}</span>
                  {gestureWeightAt(gesture, frame) > 0 && (
                    <span className="comment-assignee">{t("active")}</span>
                  )}
                  <span className="muted">
                    {gesture.clip ?? "—"} @{gesture.start_frame ?? 0}f +
                    {gesture.duration_frames ?? 0}f · w{" "}
                    {gestureWeightAt(gesture, frame).toFixed(2)}
                    {gesture.trigger ? ` · ${gesture.trigger}` : ""}
                    {(gesture.bones ?? []).length > 0
                      ? ` · ${(gesture.bones ?? []).join(", ")}`
                      : ""}
                  </span>
                </div>
              ))}
            </>
          )}

          {(profile.props ?? []).length > 0 && (
            <>
              <h4 className="collab-group-head">{t("props")}</h4>
              {(profile.props ?? []).map((prop) => (
                <div key={prop.id} className="anim-row">
                  <span className="anim-track-name">{prop.object}</span>
                  {propAttachedAt(prop, frame) && (
                    <span className="comment-assignee">{t("active")}</span>
                  )}
                  <span className="muted">
                    @{prop.socket}
                    {prop.grip_pose ? ` · grip ${prop.grip_pose}` : ""} ·{" "}
                    {prop.attach_frame ?? 0}f →{" "}
                    {prop.detach_frame == null ? "∞" : `${prop.detach_frame}f`}
                  </span>
                </div>
              ))}
            </>
          )}

          {(profile.anchors ?? []).length > 0 && (
            <>
              <h4 className="collab-group-head">{t("anchors")}</h4>
              {(profile.anchors ?? []).map((anchor) => (
                <div key={anchor.id} className="anim-row">
                  <span className="anim-track-name">{anchor.id}</span>
                  <span className="muted">
                    {anchor.kind}
                    {anchor.target ? ` → ${anchor.target}` : ""} · [
                    {(anchor.position ?? [0, 0, 0])
                      .map((v) => v.toFixed(1))
                      .join(", ")}
                    ] · r {(anchor.radius ?? 0).toFixed(2)}
                  </span>
                </div>
              ))}
            </>
          )}

          {(profile.emotions ?? []).length > 0 && (
            <>
              <h4 className="collab-group-head">{t("emotions")}</h4>
              {(profile.emotions ?? []).map((layer) => (
                <div key={layer.id} className="anim-row">
                  <span className="anim-track-name">{layer.emotion}</span>
                  <span className="muted">
                    @{layer.start_frame ?? 0}f +{layer.duration_frames ?? 0}f · w{" "}
                    {emotionWeightAt(layer, frame).toFixed(2)}
                    {(layer.values ?? []).length > 0
                      ? ` · ${(layer.values ?? [])
                          .map((v) => `${v.name} ${v.value}`)
                          .join(", ")}`
                      : ""}
                  </span>
                </div>
              ))}
            </>
          )}

          <p className="muted anim-summary">
            LOD {profile.lod?.level ?? "—"}
            {profile.lod?.max_bones ? ` · max ${profile.lod.max_bones} bones` : ""}
            {profile.lod?.facial_enabled ? " · facial" : ""}
            {profile.variant?.id ? ` · variant ${profile.variant.id}` : ""}
            {(profile.secondary_motion ?? []).length > 0
              ? ` · secondary: ${(profile.secondary_motion ?? [])
                  .map((hook) => hook.bone ?? hook.kind ?? hook.id ?? "?")
                  .join(", ")}`
              : ""}
            {profile.contact_shadow?.enabled ? " · contact shadow" : ""}
            {(profile.localized_variants ?? []).length > 0
              ? ` · ${(profile.localized_variants ?? [])
                  .map((variant) => variant.language ?? "?")
                  .join("/")}`
              : ""}
            {(profile.notes ?? []).length > 0
              ? ` · ${(profile.notes ?? []).join(" ")}`
              : ""}
          </p>
        </>
      )}

      {system.crowd_groups.length > 0 && (
        <>
          <h4 className="collab-group-head">{t("crowd")}</h4>
          {system.crowd_groups.map((group) => (
            <div key={group.id} className="anim-row">
              <span className="anim-track-name">{group.id}</span>
              <span className="muted">
                {group.character} ×{group.count ?? 0} · {group.clip ?? "—"} ·
                spacing [
                {(group.spacing ?? [0, 0, 0]).map((v) => v.toFixed(1)).join(", ")}
                ] · phase {group.phase_step_frames ?? 0}f · LOD{" "}
                {group.lod ?? "—"} · seed {group.seed ?? 0}
              </span>
            </div>
          ))}
        </>
      )}

      {system.clip_library.length > 0 && (
        <>
          <h4 className="collab-group-head">{t("clipLibrary")}</h4>
          {system.clip_library.map((entry) => (
            <div key={entry.id} className="anim-row">
              <span className="anim-track-name">{entry.name || entry.clip}</span>
              <span className="muted">
                {entry.clip}
                {entry.character ? ` · ${entry.character}` : ""} ·{" "}
                {(entry.duration_seconds ?? 0).toFixed(1)}s
                {(entry.tags ?? []).length > 0
                  ? ` · ${(entry.tags ?? []).join(", ")}`
                  : ""}
                {entry.source ? ` · ${entry.source}` : ""}
                {entry.license ? ` · ${entry.license}` : ""}
              </span>
            </div>
          ))}
        </>
      )}

      {system.retarget_profiles.length > 0 && (
        <p className="muted anim-summary">
          retarget:{" "}
          {system.retarget_profiles
            .map(
              (entry) =>
                `${entry.id ?? "?"} (${entry.category ?? "generic"})`,
            )
            .join(" · ")}
        </p>
      )}

      {system.acting_beats.length > 0 && (
        <>
          <h4 className="collab-group-head">{t("actingBeats")}</h4>
          {system.acting_beats.map((beat) => (
            <div key={beat.id} className="anim-row">
              <span className="anim-track-name">{beat.label || beat.kind}</span>
              {beatActiveAt(beat, frame) && (
                <span className="comment-assignee">{t("active")}</span>
              )}
              <span className="muted">
                {beat.kind} · {beat.character} @{beat.frame ?? 0}f +
                {beat.duration_frames ?? 0}f
                {beat.target ? ` → ${beat.target}` : ""}
              </span>
            </div>
          ))}
        </>
      )}

      {system.notes.length > 0 && (
        <>
          <h4 className="collab-group-head">{t("actingNotes")}</h4>
          {system.notes.map((note) => (
            <div key={note.id} className="anim-row">
              <span className="muted">
                @{note.frame ?? 0}f{note.character ? ` ${note.character}` : ""}
                {note.intent ? ` · ${note.intent}` : ""} — {note.text ?? ""}
              </span>
            </div>
          ))}
        </>
      )}
    </div>
  );
}

// ---- Wave 15: simulation panel ---------------------------------
// Deterministic physics/cloth/hair/particles inspector: summary
// counts, quality budget, body/joint/emitter lists, ragdoll
// weight at the playhead, structural problems, and the debug
// overlay toggle (a real setSimulation edit via onEdit).

export function SimulationPanel(props: {
  /** Selected scene as a Project view (scenes pass through). */
  project: Project;
  /** Scene-local playhead frame. */
  playheadLocal: number;
  /** Selected scene index, for scene-level simulation data. */
  sceneIndex?: number;
  /** Apply an edit (debug overlay toggle); absent = read-only. */
  onEdit?: (edit: ReturnType<typeof debugOverlayEdit>) => void;
  t: Translate;
}) {
  const { t } = props;
  const frame = props.playheadLocal;
  const system = simulationForProject(props.project, props.sceneIndex);
  const summary = simulationSummary(props.project, props.sceneIndex);

  if (!hasSimulationData(system)) {
    return (
      <div className="collab-panel anim-panel" aria-label={t("simulation")}>
        <p className="muted">{t("noSimulation")}</p>
      </div>
    );
  }

  const budget = qualityBudget(
    system.settings.quality,
    system.settings.substeps,
    system.settings.solver_iterations,
    system.settings.limits?.max_particles,
  );
  const problems = validateSimulation(system);

  return (
    <div className="collab-panel anim-panel" aria-label={t("simulation")}>
      <p>
        {t("simBodies")}: {summary.bodies} ({summary.dynamicBodies} dynamic) ·{" "}
        {t("simJoints")}: {summary.joints} · {t("simEmitters")}:{" "}
        {summary.emitters} · {t("simCloths")}: {summary.cloths} (
        {summary.clothVertices} v) · {t("simRagdolls")}: {summary.ragdolls}
      </p>
      <p className="muted">
        {t("simQuality")}: {summary.quality} · {t("simSeed")}: {summary.seed}{" "}
        · substeps {budget.substeps} · iterations {budget.iterations} ·{" "}
        {t("simParticlesEst")}: {summary.estimatedParticles} /{" "}
        {budget.particleCap}
        {summary.enabled ? "" : " · disabled"}
      </p>
      <label>
        <input
          type="checkbox"
          checked={summary.debugOverlay}
          disabled={!props.onEdit}
          onChange={(e) =>
            props.onEdit?.(debugOverlayEdit(system, e.target.checked))
          }
        />{" "}
        {t("debugOverlay")}
      </label>
      {problems.length > 0 && (
        <p className="muted">
          {t("simProblems")}: {problems.join("; ")}
        </p>
      )}
      <h4>{t("simBodies")}</h4>
      <ul>
        {system.bodies.map((body) => (
          <li key={body.id}>
            {body.id} · {body.kind ?? "Dynamic"} · {colliderKind(body.collider)}
            {body.target ? ` → ${body.target}` : ""}
            {body.ccd ? " · CCD" : ""}
          </li>
        ))}
      </ul>
      {system.joints.length > 0 && (
        <>
          <h4>{t("simJoints")}</h4>
          <ul>
            {system.joints.map((joint) => (
              <li key={joint.id}>
                {joint.id} · {joint.kind} · {joint.body_a} ↔ {joint.body_b}
                {joint.break_force ? ` · break ${joint.break_force}` : ""}
              </li>
            ))}
          </ul>
        </>
      )}
      {system.emitters.length > 0 && (
        <>
          <h4>{t("simEmitters")}</h4>
          <ul>
            {system.emitters.map((emitter) => (
              <li key={emitter.id}>
                {emitter.id} · rate {emitter.rate ?? 60}/s · burst{" "}
                {emitter.burst ?? 0} · seed {emitter.seed ?? 0} · from frame{" "}
                {emitter.start_frame ?? 0}
              </li>
            ))}
          </ul>
        </>
      )}
      {system.ragdolls.length > 0 && (
        <>
          <h4>{t("simRagdolls")}</h4>
          <ul>
            {system.ragdolls.map((ragdoll) => (
              <li key={ragdoll.id}>
                {ragdoll.id} · {(ragdoll.bones ?? []).length} bones ·{" "}
                {t("ragdollWeight")} @ {frame}:{" "}
                {ragdollWeightAt(ragdoll, frame).toFixed(2)}
              </li>
            ))}
          </ul>
        </>
      )}
      {system.cloths.length > 0 && (
        <>
          <h4>{t("simCloths")}</h4>
          <ul>
            {system.cloths.map((cloth) => (
              <li key={cloth.id}>
                {cloth.id} · {cloth.cols ?? 10}×{cloth.rows ?? 8} · pins{" "}
                {(cloth.pins ?? []).length}
                {cloth.self_collision ? " · self-collision" : ""}
              </li>
            ))}
          </ul>
        </>
      )}
    </div>
  );
}

// ---- Wave 17: context menu + workflow cockpit ------------------------

export interface ContextMenuItem {
  id: string;
  label: string;
  shortcut?: string;
  danger?: boolean;
  disabled?: boolean;
  run: () => void;
}

/** Registry-generated context menu: right-click surface, keyboard
 * dismiss (Escape), click-outside dismiss, role=menu semantics. */
export function ContextMenu(props: {
  x: number;
  y: number;
  items: ContextMenuItem[];
  onClose: () => void;
}) {
  const menuRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    menuRef.current?.querySelector<HTMLButtonElement>("button:not(:disabled)")?.focus();
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        props.onClose();
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const left = Math.max(4, Math.min(props.x, window.innerWidth - 240));
  const top = Math.max(4, Math.min(props.y, window.innerHeight - 40 - props.items.length * 30));
  return (
    <div className="context-menu-backdrop" onClick={props.onClose} onContextMenu={(e) => { e.preventDefault(); props.onClose(); }}>
      <div
        ref={menuRef}
        className="context-menu"
        role="menu"
        aria-label="Context menu"
        data-testid={TEST_IDS.contextMenu}
        style={{ left, top }}
        onClick={(e) => e.stopPropagation()}
      >
        {props.items.map((item) => (
          <button
            key={item.id}
            type="button"
            role="menuitem"
            disabled={item.disabled}
            className={item.danger ? "context-menu-item danger" : "context-menu-item"}
            aria-label={item.label}
            onClick={() => {
              props.onClose();
              item.run();
            }}
          >
            <span>{item.label}</span>
            {item.shortcut && <kbd>{item.shortcut}</kbd>}
          </button>
        ))}
      </div>
    </div>
  );
}

export interface CockpitCommandRef {
  id: string;
  title: string;
  shortcut?: string;
}

const SEARCH_KINDS: (SearchKind | "all")[] = [
  "all", "scene", "object", "character", "node", "dialogue", "cue", "marker", "comment", "action",
];

function loadLocalList<T>(key: string, parse: (text: string | null) => T): T {
  try {
    return parse(localStorage.getItem(key));
  } catch {
    return parse(null);
  }
}

/**
 * Wave 17 workflow cockpit: layout presets + dock zones, theme /
 * font / RTL / reduced-motion, palette recents+favorites, undo
 * history with jump, render queue, agent feed + approvals,
 * project search with saved filters, batch dry-run, health,
 * structured errors, declarative plugin panel example, shortcut
 * cheat sheet + rebind, onboarding. Pure models live in
 * workflows.ts; this component only renders + dispatches props.
 */
export function CockpitPanel(props: {
  t: Translate;
  demo: boolean;
  layout: LayoutState;
  onLayoutPreset: (preset: LayoutPresetName) => void;
  onLayoutChange: (layout: LayoutState) => void;
  appearance: Appearance;
  onAppearance: (appearance: Appearance) => void;
  usage: CommandUsage;
  commands: CockpitCommandRef[];
  suggestions: CockpitCommandRef[];
  onRunCommand: (id: string) => void;
  onToggleFavorite: (id: string) => void;
  history: UndoHistory;
  onJumpHistory: (index: number) => void;
  renderQueue: RenderQueue;
  onRenderAction: (id: string, action: RenderAction) => void;
  onEnqueueExport: () => void;
  agentEvents: AgentEvent[];
  approvals: ApprovalRequest[];
  onRequestApproval: () => void;
  onDecideApproval: (id: string, decision: "approved" | "rejected") => void;
  searchIndex: SearchEntity[];
  onSearchPick: (entity: SearchEntity) => void;
  batchEntities: BatchEntity[];
  batchSelectedIds: string[];
  health: HealthSummary;
  errors: StructuredError[];
  onCopyDiagnostics: () => void;
  bindings: ShortcutBindings;
  onRebind: (commandId: string, binding: string) => string;
  onResetWorkspace: () => void;
  onPluginAction: (label: string) => void;
  onContextMenu: (e: { clientX: number; clientY: number }) => void;
}) {
  const { t } = props;
  const [query, setQuery] = useState("");
  const [kind, setKind] = useState<SearchKind | "all">("all");
  const [savedFilters, setSavedFilters] = useState<SavedFilter[]>(() =>
    loadLocalList("rustmotion-cockpit-filters", parseSavedFilters),
  );
  const [batchOp, setBatchOp] = useState<BatchOperation>({ kind: "set-visible", value: false });
  const [rebindId, setRebindId] = useState(props.commands[0]?.id ?? "");
  const [rebindText, setRebindText] = useState("");
  const [rebindMessage, setRebindMessage] = useState("");
  const [dockPanel, setDockPanel] = useState<PanelId>("cockpit");
  const [tourDone, setTourDone] = useState<string[]>(() =>
    loadLocalList("rustmotion-cockpit-tour", (text) => {
      try {
        const parsed: unknown = text ? JSON.parse(text) : [];
        return Array.isArray(parsed) ? parsed.filter((x): x is string => typeof x === "string") : [];
      } catch {
        return [];
      }
    }),
  );

  const titleOf = (id: string) =>
    props.commands.find((c) => c.id === id)?.title ?? id;
  const hits = useMemo(
    () => searchEntities(props.searchIndex, query, { kind, limit: 12 }),
    [props.searchIndex, query, kind],
  );
  const batchPlan = useMemo(
    () => planBatchEdit(props.batchSelectedIds, props.batchEntities, batchOp),
    [props.batchSelectedIds, props.batchEntities, batchOp],
  );
  const cheatRows = useMemo(
    () => cheatSheetRows(props.commands, props.bindings),
    [props.commands, props.bindings],
  );
  const queueSummary = renderQueueSummary(props.renderQueue);
  const pending = pendingApprovals(props.approvals, Date.now());
  const themeIssues = validateThemeTokens(THEMES[props.appearance.theme]);
  const pluginIssues = validatePluginPanel(PLUGIN_PANEL_EXAMPLE, ["read-project"]);
  const tour = tourProgress(tourDone);

  const persistFilters = (filters: SavedFilter[]) => {
    setSavedFilters(filters);
    try {
      localStorage.setItem("rustmotion-cockpit-filters", serializeSavedFilters(filters));
    } catch {
      // storage unavailable: filters stay session-local
    }
  };
  const toggleTourStep = (id: string) => {
    const next = tourDone.includes(id)
      ? tourDone.filter((s) => s !== id)
      : [...tourDone, id];
    setTourDone(next);
    try {
      localStorage.setItem("rustmotion-cockpit-tour", JSON.stringify(next));
    } catch {
      // session-local only
    }
  };

  return (
    <div
      className="cockpit-panel"
      data-testid={TEST_IDS.cockpitPanel}
      aria-label={t("cockpit")}
      onContextMenu={(e) => {
        e.preventDefault();
        props.onContextMenu(e);
      }}
    >
      <section className="cockpit-card" aria-label={t("cockpitLayout")}>
        <h4>{t("cockpitLayout")}</h4>
        <div className="cockpit-row" role="group" aria-label={t("cockpitLayout")} data-testid={TEST_IDS.cockpitLayout}>
          {LAYOUT_PRESETS.map((preset) => (
            <button
              key={preset}
              type="button"
              className={props.layout.preset === preset ? "mini active-chip" : "mini"}
              aria-pressed={props.layout.preset === preset}
              aria-label={`Layout preset ${preset}`}
              data-testid={`cockpit-layout-${preset.toLowerCase()}`}
              onClick={() => props.onLayoutPreset(preset)}
            >
              {preset}
            </button>
          ))}
          <span className="muted">{props.layout.preset}</span>
        </div>
        <ul className="plain cockpit-zones">
          {DOCK_ZONES.map((zone) => (
            <li key={zone}>
              <span className="cockpit-zone-name">{zone}</span>{" "}
              <span className="muted">{props.layout.zones[zone].join(", ") || "—"}</span>
            </li>
          ))}
        </ul>
        <div className="cockpit-row">
          <select
            aria-label="Panel to dock"
            value={dockPanel}
            onChange={(e) => setDockPanel(e.target.value as PanelId)}
          >
            {(Object.values(props.layout.zones).flat() as PanelId[]).map((panel) => (
              <option key={panel} value={panel}>{panel}</option>
            ))}
          </select>
          {DOCK_ZONES.map((zone: DockZone) => (
            <button
              key={zone}
              type="button"
              className="mini"
              aria-label={`Dock ${dockPanel} to ${zone}`}
              onClick={() => props.onLayoutChange(movePanel(props.layout, dockPanel, zone))}
            >
              →{zone}
            </button>
          ))}
        </div>
        <div className="cockpit-row">
          <button
            type="button"
            className="mini"
            aria-label={t("cockpitReset")}
            data-testid="cockpit-reset-workspace"
            onClick={props.onResetWorkspace}
          >
            {t("cockpitReset")}
          </button>
        </div>
      </section>

      <section className="cockpit-card" aria-label={t("cockpitTheme")}>
        <h4>{t("cockpitTheme")}</h4>
        <div className="cockpit-row" role="group" aria-label={t("cockpitTheme")} data-testid={TEST_IDS.cockpitTheme}>
          {THEME_NAMES.map((theme: ThemeName) => (
            <button
              key={theme}
              type="button"
              className={props.appearance.theme === theme ? "mini active-chip" : "mini"}
              aria-pressed={props.appearance.theme === theme}
              aria-label={`Theme ${theme}`}
              data-testid={`cockpit-theme-${theme}`}
              onClick={() => props.onAppearance({ ...props.appearance, theme })}
            >
              {theme}
            </button>
          ))}
        </div>
        <div className="cockpit-row">
          <label>
            {t("cockpitFontScale")}
            <select
              aria-label={t("cockpitFontScale")}
              value={props.appearance.fontScale}
              onChange={(e) =>
                props.onAppearance({ ...props.appearance, fontScale: Number(e.target.value) })
              }
            >
              {FONT_SCALES.map((scale) => (
                <option key={scale} value={scale}>{Math.round(scale * 100)}%</option>
              ))}
            </select>
          </label>
          <label>
            <input
              type="checkbox"
              checked={props.appearance.rtl}
              aria-label={t("cockpitRtl")}
              data-testid="cockpit-rtl"
              onChange={(e) => props.onAppearance({ ...props.appearance, rtl: e.target.checked })}
            />{" "}
            {t("cockpitRtl")}
          </label>
          <label>
            <input
              type="checkbox"
              checked={props.appearance.reducedMotion}
              aria-label={t("cockpitReducedMotion")}
              data-testid="cockpit-reduced-motion"
              onChange={(e) =>
                props.onAppearance({ ...props.appearance, reducedMotion: e.target.checked })
              }
            />{" "}
            {t("cockpitReducedMotion")}
          </label>
        </div>
        <p className="muted">
          {themeIssues.length === 0
            ? "Contrast checks pass for this theme."
            : `Contrast issues: ${themeIssues.map((i) => i.pair).join(", ")}`}
        </p>
      </section>

      <section className="cockpit-card" aria-label={t("cockpitRecents")}>
        <h4>{t("cockpitRecents")}</h4>
        {props.usage.favorites.length > 0 && (
          <p className="cockpit-line">
            <span className="cockpit-zone-name">★ {t("cockpitFavorites")}</span>{" "}
            {props.usage.favorites.map((id) => (
              <button key={id} type="button" className="mini" aria-label={`Run ${titleOf(id)}`} onClick={() => props.onRunCommand(id)}>
                {titleOf(id)}
              </button>
            ))}
          </p>
        )}
        {props.usage.recents.length === 0 ? (
          <p className="muted">{t("cockpitNoRecents")}</p>
        ) : (
          <ul className="plain">
            {props.usage.recents.slice(0, 6).map((recent) => (
              <li key={recent.id} className="cockpit-line">
                <button type="button" className="mini" aria-label={`Run ${titleOf(recent.id)}`} onClick={() => props.onRunCommand(recent.id)}>
                  {titleOf(recent.id)}
                </button>
                <span className="muted">×{recent.count}</span>
                <button
                  type="button"
                  className="mini"
                  aria-label={`${props.usage.favorites.includes(recent.id) ? "Unfavorite" : "Favorite"} ${titleOf(recent.id)}`}
                  aria-pressed={props.usage.favorites.includes(recent.id)}
                  onClick={() => props.onToggleFavorite(recent.id)}
                >
                  {props.usage.favorites.includes(recent.id) ? "★" : "☆"}
                </button>
              </li>
            ))}
          </ul>
        )}
        {props.suggestions.length > 0 && (
          <p className="cockpit-line muted">
            Suggested:{" "}
            {props.suggestions.slice(0, 4).map((command) => (
              <button key={command.id} type="button" className="mini" aria-label={`Run ${command.title}`} onClick={() => props.onRunCommand(command.id)}>
                {command.title}
              </button>
            ))}
          </p>
        )}
      </section>

      <section className="cockpit-card" aria-label={t("cockpitUndoHistory")} data-testid={TEST_IDS.cockpitUndoHistory}>
        <h4>{t("cockpitUndoHistory")}</h4>
        {props.history.entries.length === 0 ? (
          <p className="muted">No edits yet this session — history entries appear here.</p>
        ) : (
          <ul className="plain cockpit-scroll">
            {props.history.entries.map((entry, index) => (
              <li key={entry.id} className={index === props.history.cursor ? "cockpit-line current" : "cockpit-line"}>
                <button
                  type="button"
                  className="mini"
                  disabled={index === props.history.cursor}
                  aria-label={`Jump to ${entry.label}`}
                  data-testid={`cockpit-history-${index}`}
                  onClick={() => props.onJumpHistory(index)}
                >
                  {index === props.history.cursor ? "●" : "○"} {entry.label}
                </button>
              </li>
            ))}
          </ul>
        )}
        {props.history.branchingNote && <p className="muted">{props.history.branchingNote}</p>}
      </section>

      <section className="cockpit-card" aria-label={t("cockpitRenderQueue")} data-testid={TEST_IDS.cockpitRenderQueue}>
        <h4>{t("cockpitRenderQueue")}</h4>
        <p className="muted cockpit-line">
          {queueSummary.queued} queued · {queueSummary.running} running ·{" "}
          {queueSummary.blocked} blocked · {queueSummary.done} done ·{" "}
          {queueSummary.failed} failed · {queueSummary.cancelled} cancelled
        </p>
        <div className="cockpit-row">
          <button
            type="button"
            className="mini"
            aria-label={t("exportMp4")}
            data-testid="cockpit-enqueue-export"
            onClick={props.onEnqueueExport}
          >
            {t("exportMp4")}{props.demo ? " (Tauri only)" : ""}
          </button>
        </div>
        {props.renderQueue.jobs.length === 0 ? (
          <p className="muted">No render jobs yet — export enqueues one here.</p>
        ) : (
          <ul className="plain cockpit-scroll">
            {[...props.renderQueue.jobs].reverse().slice(0, 6).map((job) => (
              <li key={job.id} className="cockpit-job">
                <span className="cockpit-line">
                  <strong>{job.label}</strong>
                  <span className="muted">{job.status} · {Math.round(job.progress * 100)}% · try {job.attempts}</span>
                  {(job.status === "queued" || job.status === "running" || job.status === "blocked") && (
                    <button type="button" className="mini" aria-label={`${t("cockpitCancel")} ${job.label}`} onClick={() => props.onRenderAction(job.id, { type: "cancel" })}>
                      {t("cockpitCancel")}
                    </button>
                  )}
                  {(job.status === "failed" || job.status === "cancelled" || job.status === "blocked") && (
                    <button type="button" className="mini" aria-label={`${t("cockpitRetry")} ${job.label}`} onClick={() => props.onRenderAction(job.id, { type: "retry" })}>
                      {t("cockpitRetry")}
                    </button>
                  )}
                </span>
                <span className="cockpit-progress" aria-hidden="true">
                  <span style={{ width: `${Math.round(job.progress * 100)}%` }} />
                </span>
                <span className="muted cockpit-job-log">{job.log.at(-1) ?? ""}</span>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="cockpit-card" aria-label={t("cockpitAgentFeed")} data-testid={TEST_IDS.cockpitAgentFeed}>
        <h4>{t("cockpitAgentFeed")} · {t("cockpitApprovals")}</h4>
        {pending.length > 0 ? (
          <ul className="plain">
            {pending.map((request) => (
              <li key={request.id} className="cockpit-approval">
                <span>
                  {request.destructive ? "⚠ " : ""}{request.summary}
                  <span className="muted"> (expires {new Date(request.expiresAt).toLocaleTimeString()})</span>
                </span>
                <span className="cockpit-row">
                  <button type="button" className="mini" aria-label={`${t("cockpitApprove")} ${request.summary}`} data-testid="cockpit-approve" onClick={() => props.onDecideApproval(request.id, "approved")}>
                    {t("cockpitApprove")}
                  </button>
                  <button type="button" className="mini" aria-label={`${t("cockpitReject")} ${request.summary}`} data-testid="cockpit-reject" onClick={() => props.onDecideApproval(request.id, "rejected")}>
                    {t("cockpitReject")}
                  </button>
                </span>
              </li>
            ))}
          </ul>
        ) : (
          <p className="muted">No pending approvals. Destructive actions ask here first.</p>
        )}
        <div className="cockpit-row">
          <button
            type="button"
            className="mini"
            aria-label="Request approval to delete the current selection"
            data-testid="cockpit-request-approval"
            onClick={props.onRequestApproval}
          >
            Request approval: delete selection
          </button>
        </div>
        {props.agentEvents.length === 0 ? (
          <p className="muted">No agent activity yet this session.</p>
        ) : (
          <ul className="plain cockpit-scroll">
            {[...props.agentEvents].reverse().slice(0, 8).map((event) => (
              <li key={event.id} className="event-row">
                <span className="event-kind">{event.kind}</span>
                <span className="event-summary" title={event.summary}>{event.summary}</span>
                <span className="muted event-time">{new Date(event.at).toLocaleTimeString()}</span>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="cockpit-card cockpit-wide" aria-label={t("cockpitSearch")}>
        <h4>{t("cockpitSearch")}</h4>
        <div className="cockpit-row">
          <input
            value={query}
            placeholder={t("cockpitSearchPlaceholder")}
            aria-label={t("cockpitSearch")}
            data-testid={TEST_IDS.cockpitSearch}
            onChange={(e) => setQuery(e.target.value)}
          />
          <select aria-label="Search kind" value={kind} onChange={(e) => setKind(e.target.value as SearchKind | "all")}>
            {SEARCH_KINDS.map((k) => (
              <option key={k} value={k}>{k}</option>
            ))}
          </select>
          <button
            type="button"
            className="mini"
            aria-label="Save current search as a smart collection"
            disabled={!query.trim()}
            onClick={() =>
              persistFilters(
                upsertSavedFilter(savedFilters, {
                  id: `filter-${query.trim().toLowerCase().replace(/[^a-z0-9]+/g, "-")}`,
                  name: query.trim(),
                  query: query.trim(),
                  kind,
                }),
              )
            }
          >
            Save filter
          </button>
        </div>
        {savedFilters.length > 0 && (
          <p className="cockpit-line muted">
            Smart collections:{" "}
            {savedFilters.map((filter) => (
              <button
                key={filter.id}
                type="button"
                className="mini"
                aria-label={`Apply saved filter ${filter.name}`}
                onClick={() => {
                  setQuery(filter.query);
                  setKind(filter.kind);
                }}
              >
                {filter.name} ({applySavedFilter(props.searchIndex, filter).length})
              </button>
            ))}
          </p>
        )}
        <ul className="plain cockpit-scroll">
          {hits.map(({ entity }) => (
            <li key={entity.id}>
              <button
                type="button"
                className="tree"
                aria-label={`Go to ${entity.kind} ${entity.title}`}
                onClick={() => props.onSearchPick(entity)}
              >
                <span className="cockpit-zone-name">{entity.kind}</span> {entity.title}{" "}
                <span className="muted">{entity.detail}</span>
              </button>
            </li>
          ))}
          {hits.length === 0 && <li className="muted">No matches.</li>}
        </ul>
      </section>

      <section className="cockpit-card" aria-label={t("cockpitBatch")}>
        <h4>{t("cockpitBatch")}</h4>
        <div className="cockpit-row">
          <select
            aria-label="Batch operation"
            value={batchOp.kind}
            onChange={(e) => {
              const opKind = e.target.value as BatchOperation["kind"];
              setBatchOp(
                opKind === "set-visible"
                  ? { kind: opKind, value: false }
                  : opKind === "set-locked"
                    ? { kind: opKind, value: true }
                    : opKind === "tag"
                      ? { kind: opKind, value: "hero" }
                      : { kind: opKind },
              );
            }}
          >
            <option value="set-visible">Hide selected</option>
            <option value="set-locked">Lock selected</option>
            <option value="tag">Tag selected</option>
            <option value="delete">Delete selected</option>
          </select>
          <span className="muted">
            {batchPlan.counts.affected}/{batchPlan.counts.requested} affected,{" "}
            {batchPlan.counts.skipped} skipped
          </span>
        </div>
        {batchPlan.affectedIds.length > 0 && (
          <p className="muted cockpit-line">Would apply atomically to: {batchPlan.affectedIds.join(", ")}</p>
        )}
        {batchPlan.skipped.map((skip) => (
          <p key={skip.id} className="muted cockpit-line">skip {skip.id}: {skip.reason}</p>
        ))}
        {batchPlan.warnings.map((warning) => (
          <p key={warning} className="cockpit-line">⚠ {warning}</p>
        ))}
        <p className="muted">Dry-run only here — applying dispatches one atomic batch edit.</p>
      </section>

      <section className="cockpit-card" aria-label={t("cockpitHealth")}>
        <h4>{t("cockpitHealth")}</h4>
        <p className="cockpit-line">
          <strong>{props.health.status}</strong>
          <span className="muted">
            score {props.health.score}/100 · {props.health.counts.error} errors ·{" "}
            {props.health.counts.warning} warnings · {props.health.counts.info} info
          </span>
        </p>
        <ul className="plain cockpit-scroll">
          {props.health.topIssues.map((issue, index) => (
            <li key={`${issue.source}-${index}`} className="cockpit-line">
              <span className="cockpit-zone-name">{issue.source}/{issue.severity}</span>{" "}
              <span title={issue.message}>{issue.message}</span>
            </li>
          ))}
          {props.health.topIssues.length === 0 && (
            <li className="muted">No script, rig, asset or simulation diagnostics.</li>
          )}
        </ul>
      </section>

      <section className="cockpit-card" aria-label={t("cockpitErrors")}>
        <h4>{t("cockpitErrors")}</h4>
        {props.errors.length === 0 ? (
          <p className="muted">No structured errors this session.</p>
        ) : (
          <ul className="plain cockpit-scroll">
            {props.errors.map((error, index) => (
              <li key={`${error.code}-${index}`} className="cockpit-line">
                <span className="error-code">{error.code}</span> {error.message}
                <span className="muted"> — {error.hint}</span>
              </li>
            ))}
          </ul>
        )}
        <button
          type="button"
          className="mini"
          aria-label={t("cockpitCopyDiagnostics")}
          data-testid="cockpit-copy-diagnostics"
          onClick={props.onCopyDiagnostics}
        >
          {t("cockpitCopyDiagnostics")}
        </button>
      </section>

      <section className="cockpit-card" aria-label={t("cockpitPlugin")}>
        <h4>{t("cockpitPlugin")}</h4>
        <p className="cockpit-line">
          <strong>{PLUGIN_PANEL_EXAMPLE.title}</strong>
          <span className="muted">capabilities: {PLUGIN_PANEL_EXAMPLE.capabilities.join(", ")}</span>
        </p>
        <p className="muted">
          Declarative only: fields and named actions, no arbitrary code execution.
          {pluginIssues.length === 0 ? " Descriptor valid." : ` Issues: ${pluginIssues.join("; ")}`}
        </p>
        {PLUGIN_PANEL_EXAMPLE.fields.map((field) => (
          <label key={field.id} className="cockpit-line">
            {field.label}
            {field.kind === "toggle" ? (
              <input type="checkbox" aria-label={field.label} />
            ) : (
              <input type={field.kind === "number" ? "number" : "text"} aria-label={field.label} />
            )}
          </label>
        ))}
        <div className="cockpit-row">
          {PLUGIN_PANEL_EXAMPLE.actions.map((action) => (
            <button
              key={action.id}
              type="button"
              className="mini"
              aria-label={`${action.label} (declarative example)`}
              onClick={() => props.onPluginAction(action.label)}
            >
              {action.label}
            </button>
          ))}
        </div>
      </section>

      <section className="cockpit-card cockpit-wide" aria-label={t("cockpitCheatsheet")} data-testid={TEST_IDS.cockpitCheatsheet}>
        <h4>{t("cockpitCheatsheet")}</h4>
        <div className="cockpit-row">
          <select aria-label="Command to rebind" value={rebindId} onChange={(e) => setRebindId(e.target.value)}>
            {props.commands.map((command) => (
              <option key={command.id} value={command.id}>{command.title}</option>
            ))}
          </select>
          <input
            value={rebindText}
            placeholder="Ctrl+Shift+P"
            aria-label="New shortcut binding"
            data-testid="cockpit-rebind-input"
            onChange={(e) => setRebindText(e.target.value)}
          />
          <button
            type="button"
            className="mini"
            aria-label="Apply shortcut rebind"
            data-testid="cockpit-rebind-apply"
            onClick={() => setRebindMessage(props.onRebind(rebindId, rebindText))}
          >
            Rebind
          </button>
          {rebindMessage && <span className="muted">{rebindMessage}</span>}
        </div>
        <ul className="plain cockpit-scroll cockpit-cheat">
          {cheatRows.map((row) => (
            <li key={row.commandId} className="shortcut-row">
              <kbd>{row.binding}</kbd>
              <span>{row.title}</span>
            </li>
          ))}
        </ul>
      </section>

      <section className="cockpit-card" aria-label={t("cockpitOnboarding")}>
        <h4>{t("cockpitOnboarding")} · {tour.done}/{tour.total} ({tour.percent}%)</h4>
        <ul className="plain">
          {TOUR_STEPS.map((step) => (
            <li key={step.id}>
              <label className="cockpit-line">
                <input
                  type="checkbox"
                  checked={tourDone.includes(step.id)}
                  aria-label={`Tour step ${step.title}`}
                  onChange={() => toggleTourStep(step.id)}
                />
                <span>
                  <strong>{step.title}</strong>{" "}
                  <span className="muted">{step.body}</span>
                </span>
              </label>
            </li>
          ))}
        </ul>
      </section>
    </div>
  );
}
