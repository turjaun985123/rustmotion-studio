import { useEffect, useState } from "react";
import type { Color, Vec3 } from "./types";

// Shared inspector field controls: commit on blur/Enter/release,
// never per keystroke, so every commit is one validated edit.

export function NumField(props: {
  label: string;
  value: number;
  step?: number;
  onCommit: (value: number) => void;
}) {
  return (
    <label className="field">
      <span>{props.label}</span>
      <input
        type="number"
        step={props.step ?? 1}
        defaultValue={props.value}
        key={`${props.label}-${props.value}`}
        aria-label={props.label}
        onBlur={(e) => {
          const v = Number(e.target.value);
          if (Number.isFinite(v) && v !== props.value) props.onCommit(v);
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter") (e.target as HTMLInputElement).blur();
        }}
      />
    </label>
  );
}

export function TextField(props: {
  label: string;
  value: string;
  multiline?: boolean;
  onCommit: (value: string) => void;
}) {
  const commit = (v: string) => {
    if (v !== props.value) props.onCommit(v);
  };
  return (
    <label className="field wide">
      <span>{props.label}</span>
      {props.multiline ? (
        <textarea
          defaultValue={props.value}
          key={`${props.label}-${props.value}`}
          rows={3}
          aria-label={props.label}
          onBlur={(e) => commit(e.target.value)}
        />
      ) : (
        <input
          type="text"
          defaultValue={props.value}
          key={`${props.label}-${props.value}`}
          aria-label={props.label}
          onBlur={(e) => commit(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") (e.target as HTMLInputElement).blur();
          }}
        />
      )}
    </label>
  );
}

/** Range slider that previews locally and commits on release. */
export function SliderField(props: {
  label: string;
  value: number;
  min: number;
  max: number;
  step: number;
  onCommit: (value: number) => void;
}) {
  const [value, setValue] = useState(props.value);
  useEffect(() => setValue(props.value), [props.value]);
  const commit = () => {
    if (value !== props.value) props.onCommit(value);
  };
  return (
    <label className="field slider-field">
      <span>{props.label}</span>
      <input
        type="range"
        min={props.min}
        max={props.max}
        step={props.step}
        value={value}
        aria-label={props.label}
        onChange={(e) => setValue(Number(e.target.value))}
        onPointerUp={commit}
        onBlur={commit}
        onKeyUp={(e) => {
          if (e.key.startsWith("Arrow")) commit();
        }}
      />
      <output>{value.toFixed(2)}</output>
    </label>
  );
}

export function ToggleField(props: {
  label: string;
  value: boolean;
  onCommit: (value: boolean) => void;
}) {
  return (
    <label className="field">
      <span>{props.label}</span>
      <input
        type="checkbox"
        checked={props.value}
        aria-label={props.label}
        onChange={(e) => props.onCommit(e.target.checked)}
      />
    </label>
  );
}

/** Linear Color <-> sRGB hex picker (sqrt/square approximation,
 * matching the object color swatch). Alpha is preserved. */
export function ColorField(props: {
  label: string;
  value: Color;
  onCommit: (color: Color) => void;
}) {
  const c = props.value;
  const hex = (v: number) =>
    Math.round(Math.sqrt(Math.max(0, Math.min(1, v))) * 255)
      .toString(16)
      .padStart(2, "0");
  return (
    <label className="field">
      <span>{props.label}</span>
      <input
        type="color"
        value={`#${hex(c.r)}${hex(c.g)}${hex(c.b)}`}
        aria-label={props.label}
        onChange={(e) => {
          const n = parseInt(e.target.value.slice(1), 16);
          const lin = (byte: number) => (byte / 255) ** 2;
          props.onCommit({
            r: lin((n >> 16) & 255),
            g: lin((n >> 8) & 255),
            b: lin(n & 255),
            a: c.a,
          });
        }}
      />
    </label>
  );
}

export function Vec3Fields(props: {
  label: string;
  value: Vec3;
  step?: number;
  onCommit: (value: Vec3) => void;
}) {
  return (
    <div className="field-row">
      <span className="field-group">{props.label}</span>
      {(["x", "y", "z"] as const).map((axis) => (
        <NumField
          key={axis}
          label={axis}
          value={props.value[axis]}
          step={props.step ?? 0.1}
          onCommit={(v) => props.onCommit({ ...props.value, [axis]: v })}
        />
      ))}
    </div>
  );
}

/** CSS color for a linear Color (sqrt approximation, as swatches). */
export function colorCss(c: Color): string {
  const ch = (v: number) => Math.round(Math.sqrt(Math.max(0, Math.min(1, v))) * 255);
  return `rgb(${ch(c.r)},${ch(c.g)},${ch(c.b)})`;
}
