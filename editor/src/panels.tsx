import {
  useEffect,
  useMemo,
  useRef,
  useState,
  type PointerEvent as ReactPointerEvent,
} from "react";
import {
  assetKind,
  formatBytes,
  shortSha,
  type AssetInfo,
} from "./assets";
import { filterCommands } from "./commands";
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
import type { LoopRegion, StoreError, StoreEvent } from "./store";
import {
  defaultLightColor,
  normalizeLights,
  type AnimatedProperty,
  type Easing,
  type Edit,
  type Lights,
  type LightsInput,
  type LoopMode,
  type Marker,
  type Project,
  type Region,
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
  run: () => void;
}

export function CommandPalette(props: {
  items: PaletteItem[];
  placeholder: string;
  onClose: () => void;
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
              <span>{item.title}</span>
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
      <h4>Directional</h4>
      <ToggleField
        label="directional"
        value={dir !== null}
        onCommit={(on) =>
          commit({
            directional: on
              ? {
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
                  position: { x: 0, y: 1.5, z: 0 },
                  color: defaultLightColor(),
                  intensity: 1,
                  range: 0,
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
          </div>
        );
      })}
    </>
  );
}
