// Wave 20: Finishing / Export panel. Delivery presets, range,
// loudness targets, caption reading-speed check, and the exact
// CLI commands that run the export (demo mode cannot encode;
// the Tauri app / CLI / MCP finish_export job does).

import { useMemo, useState } from "react";
import { translator, type Lang } from "./i18n";
import {
  DELIVERY_PRESETS,
  LOUDNESS_TARGETS,
  aspectLabel,
  batchCommand,
  captionCps,
  captionVerdict,
  exportCommand,
  presetByName,
} from "./finishing";

export function FinishingPanel({
  lang,
  projectName,
}: {
  lang: Lang;
  projectName: string;
}) {
  const t = translator(lang);
  const [presetName, setPresetName] = useState("reels-9x16");
  const [range, setRange] = useState("all");
  const [caption, setCaption] = useState("আমি স্কুলে যাচ্ছি, বিশ্বাস করো!");
  const [captionSeconds, setCaptionSeconds] = useState(2.6);
  const preset = presetByName(presetName) ?? DELIVERY_PRESETS[0];
  const command = useMemo(
    () => exportCommand(projectName || "fox-dialogue", presetName, range),
    [projectName, presetName, range],
  );
  const cps = captionCps(caption, captionSeconds);

  return (
    <div className="panel-body" data-testid="finishing-panel">
      <h3>
        {t("finishing")} — ডেলিভারি এক্সপোর্ট
      </h3>
      <p>
        Presets carry measurable settings (size, codec, container,
        loudness). Every export is probe + decode + loudness
        verified with a proof manifest.
      </p>
      <label>
        Preset{" "}
        <select
          value={presetName}
          onChange={(event) => setPresetName(event.target.value)}
          data-testid="finishing-preset"
        >
          {DELIVERY_PRESETS.map((item) => (
            <option key={item.name} value={item.name}>
              {item.name} ({aspectLabel(item)})
            </option>
          ))}
        </select>
      </label>{" "}
      <label>
        Range{" "}
        <input
          value={range}
          onChange={(event) => setRange(event.target.value)}
          size={14}
          aria-label="Export range"
        />
      </label>
      <p>
        {preset.description} · {preset.width ?? "project"}x
        {preset.height ?? "size"} · {preset.codec} · .{preset.container}
        {preset.alpha ? " · alpha" : ""}
        {preset.loudness ? ` · loudness ${preset.loudness}` : ""}
      </p>
      <p>
        <code>{command}</code>
      </p>
      <p>
        Batch:{" "}
        <code>
          {batchCommand(projectName || "fox-dialogue", [
            "youtube-1080p",
            "reels-9x16",
            "square-1x1",
          ])}
        </code>
      </p>
      <p>
        Loudness:{" "}
        {LOUDNESS_TARGETS.map(
          (target) => `${target.name} ${target.lufs} LUFS / ${target.truePeak} dBTP`,
        ).join(" · ")}
      </p>
      <label>
        Caption check{" "}
        <input
          value={caption}
          onChange={(event) => setCaption(event.target.value)}
          size={36}
          aria-label="Caption text"
        />
      </label>{" "}
      <label>
        seconds{" "}
        <input
          type="number"
          value={captionSeconds}
          step={0.1}
          min={0.1}
          onChange={(event) =>
            setCaptionSeconds(Number(event.target.value) || 0.1)
          }
          style={{ width: 64 }}
        />
      </label>{" "}
      <span>
        {cps.toFixed(1)} chars/s — {captionVerdict(cps)}
      </span>
      <p className="muted">
        Audio: dialogue/music/effects stems with ducking, EQ,
        compression and a true-peak ceiling. Subtitles: burn-in
        karaoke + soft tracks (bn default, en) with language,
        default and forced flags.
      </p>
    </div>
  );
}
