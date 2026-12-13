// Wave 18: asset import wizard panel.
//
// Stages an import plan (assets.ts buildImportPlan) and shows
// the interchange fidelity matrix, credits summary and relink
// suggestions. With no props it renders demo data so the CI
// screenshot / demo mode shows meaningful content; the parent
// passes real inventory/candidates and receives the staged
// plan via onImport. Nothing is copied from here — execution
// belongs to the bridge.

import { useMemo, useState } from "react";
import {
  INTERCHANGE_FEATURES,
  INTERCHANGE_MATRIX,
  buildCreditsManifest,
  buildImportPlan,
  formatBytes,
  planImageDerivative,
  rankRelinkCandidates,
  shortSha,
  type ImportCandidate,
  type ImportPlan,
  type InventoryEntry,
  type LicensedAsset,
  type MissingAsset,
  type RelinkCandidate,
} from "./assets";
import { translator, type Lang } from "./i18n";

export interface ImportWizardPanelProps {
  lang?: Lang;
  inventory?: readonly InventoryEntry[];
  candidates?: readonly ImportCandidate[];
  licensedAssets?: readonly LicensedAsset[];
  missing?: MissingAsset;
  relinkCandidates?: readonly RelinkCandidate[];
  onImport?: (plan: ImportPlan) => void;
}

const DEMO_INVENTORY: InventoryEntry[] = [
  { path: "assets/Fox.glb", sha256: "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4", kind: "model" },
  { path: "assets/badge.png", sha256: "11112222333344445555666677778888", kind: "image" },
  { path: "audio/music.wav", sha256: "9999aaaabbbbccccddddeeeeffff0000", kind: "audio" },
];

const DEMO_CANDIDATES: ImportCandidate[] = [
  { name: "Fox.glb", size: 2_400_000, sha256: "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4" },
  { name: "lantern.obj", size: 180_000, sha256: "22223333444455556666777788889999" },
  { name: "badge.png", size: 96_000, sha256: "ffffeeeeddddccccbbbbaaaa99998888" },
  { name: "hero.fbx", size: 5_100_000 },
  { name: "walk-cycle.json", size: 42_000 },
  { name: "subtitle-font.woff2", size: 88_000 },
  { name: "scene.usda", size: 310_000 },
  { name: "props-pack.zip", size: 12_000_000 },
  { name: "voice-take.wav", size: 72 * 1024 * 1024 },
  { name: "../outside.png", size: 10_000 },
];

const DEMO_LICENSED: LicensedAsset[] = [
  { path: "assets/Fox.glb", license: "CC-BY 4.0", author: "Studio Example", source: "example.org/fox" },
  { path: "assets/badge.png", license: "MIT", author: "Icon Maker" },
  { path: "audio/music.wav", license: "CC0 1.0" },
  { path: "assets/lantern.obj" },
];

const DEMO_MISSING: MissingAsset = {
  path: "assets/fox-hero.glb",
  sha256: "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4",
};

const DEMO_RELINK: RelinkCandidate[] = [
  { path: "downloads/fox-hero.glb" },
  { path: "assets/Fox.glb", sha256: "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4" },
  { path: "assets/fox-hero-v2.glb" },
  { path: "assets/lantern.obj" },
];

const STR = {
  en: {
    title: "Import wizard",
    demoNote: "Demo candidates; real files stage through the desktop app.",
    addName: "File name",
    addSize: "Size (KB)",
    add: "Stage file",
    file: "File",
    format: "Format",
    action: "Action",
    destination: "Destination",
    warnings: "Warnings",
    planSummary: "staged",
    toCopy: "to copy",
    matrix: "Interchange fidelity",
    credits: "Credits",
    creditsMissing: "missing license",
    relink: "Relink suggestions for",
    derivative: "Image derivative (4096×2048 → web)",
    noWarnings: "—",
  },
  bn: {
    title: "ইমপোর্ট উইজার্ড",
    demoNote: "ডেমো ফাইল; আসল ফাইল ডেস্কটপ অ্যাপ দিয়ে স্টেজ হবে।",
    addName: "ফাইলের নাম",
    addSize: "আকার (KB)",
    add: "ফাইল যোগ করুন",
    file: "ফাইল",
    format: "ফরম্যাট",
    action: "অ্যাকশন",
    destination: "গন্তব্য",
    warnings: "সতর্কতা",
    planSummary: "স্টেজ করা",
    toCopy: "কপি হবে",
    matrix: "ইন্টারচেঞ্জ ফিডেলিটি",
    credits: "ক্রেডিট",
    creditsMissing: "লাইসেন্স নেই",
    relink: "রিলিংক পরামর্শ:",
    derivative: "ছবির ডেরিভেটিভ (4096×2048 → ওয়েব)",
    noWarnings: "—",
  },
} as const;

const cellStyle = { padding: "2px 6px", textAlign: "left" as const, verticalAlign: "top" as const };
const tableStyle = { width: "100%", fontSize: 11, borderCollapse: "collapse" as const };

export function ImportWizardPanel(props: ImportWizardPanelProps) {
  const lang = props.lang ?? "en";
  const t = translator(lang);
  const s = STR[lang];
  const isDemo = props.candidates === undefined && props.inventory === undefined;

  const [extra, setExtra] = useState<ImportCandidate[]>([]);
  const [nameInput, setNameInput] = useState("");
  const [sizeInput, setSizeInput] = useState("256");

  const inventory = props.inventory ?? DEMO_INVENTORY;
  const candidates = useMemo(
    () => [...(props.candidates ?? DEMO_CANDIDATES), ...extra],
    [props.candidates, extra],
  );
  const plan = useMemo(
    () => buildImportPlan(candidates, inventory),
    [candidates, inventory],
  );
  const credits = useMemo(
    () => buildCreditsManifest(props.licensedAssets ?? DEMO_LICENSED),
    [props.licensedAssets],
  );
  const missing = props.missing ?? DEMO_MISSING;
  const relink = useMemo(
    () => rankRelinkCandidates(missing, props.relinkCandidates ?? DEMO_RELINK),
    [missing, props.relinkCandidates],
  );
  const derivative = planImageDerivative({ width: 4096, height: 2048, hasAlpha: true }, "web");

  const stageFile = () => {
    const name = nameInput.trim();
    if (!name) return;
    const kb = Number(sizeInput);
    setExtra((prev) => [
      ...prev,
      { name, size: Number.isFinite(kb) && kb > 0 ? Math.round(kb * 1024) : 1024 },
    ]);
    setNameInput("");
  };

  return (
    <section
      className="collab-panel anim-panel"
      data-testid="import-wizard"
      aria-label={s.title}
    >
      <div className="collab-group-head">{s.title}</div>
      {isDemo && <p className="muted">{s.demoNote}</p>}

      <div className="field-row">
        <label className="field">
          <span>{s.addName}</span>
          <input
            value={nameInput}
            placeholder="character.glb"
            onChange={(e) => setNameInput(e.target.value)}
            onKeyDown={(e) => { if (e.key === "Enter") stageFile(); }}
          />
        </label>
        <label className="field">
          <span>{s.addSize}</span>
          <input
            type="number"
            min={1}
            value={sizeInput}
            onChange={(e) => setSizeInput(e.target.value)}
          />
        </label>
        <button type="button" className="mini" onClick={stageFile}>
          {s.add}
        </button>
      </div>

      <p className="muted">
        {plan.entries.length} {s.planSummary} · {plan.counts.import} import ·{" "}
        {plan.counts.dedupe} dedupe · {plan.counts.conflict} conflict ·{" "}
        {plan.counts.quarantine} quarantine · {plan.counts.unsupported} unsupported ·{" "}
        {formatBytes(plan.importBytes)} {s.toCopy}
      </p>

      <div style={{ overflowX: "auto" }}>
        <table style={tableStyle} data-testid="import-plan">
          <thead>
            <tr>
              <th style={cellStyle}>{s.file}</th>
              <th style={cellStyle}>{s.format}</th>
              <th style={cellStyle}>{s.action}</th>
              <th style={cellStyle}>{s.destination}</th>
              <th style={cellStyle}>{s.warnings}</th>
            </tr>
          </thead>
          <tbody>
            {plan.entries.map((entry, i) => (
              <tr key={`${i}-${entry.name}-${entry.sha256 ?? ""}`}>
                <td style={cellStyle}>
                  {entry.name}
                  <span className="muted">
                    {" "}· {formatBytes(entry.size)} · {shortSha(entry.sha256)}
                  </span>
                </td>
                <td style={cellStyle}>{entry.format} ({entry.supported})</td>
                <td style={cellStyle}>
                  <span className={entry.action === "import" ? "mini active" : "mini"}>
                    {entry.action}
                  </span>
                </td>
                <td style={cellStyle}>{entry.destination ?? s.noWarnings}</td>
                <td style={cellStyle} className="muted">
                  {entry.warnings.length > 0 ? entry.warnings.join("; ") : s.noWarnings}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="field-row">
        <button
          type="button"
          className="mini"
          disabled={plan.counts.import === 0}
          onClick={() => props.onImport?.(plan)}
        >
          {t("importAsset")}
        </button>
        <span className="muted">
          {s.derivative}: {derivative.width}×{derivative.height} {derivative.format},{" "}
          {derivative.mipLevels} mip
        </span>
      </div>

      <div className="collab-group-head">{s.matrix}</div>
      <div style={{ overflowX: "auto" }}>
        <table style={tableStyle} data-testid="interchange-matrix">
          <thead>
            <tr>
              <th style={cellStyle}>{s.format}</th>
              {INTERCHANGE_FEATURES.map((feature) => (
                <th key={feature} style={cellStyle}>{feature}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {INTERCHANGE_MATRIX.map((row) => (
              <tr key={row.format} title={row.note}>
                <td style={cellStyle}>{row.label}</td>
                {INTERCHANGE_FEATURES.map((feature) => (
                  <td key={feature} style={cellStyle}>
                    {row.features[feature] === "full"
                      ? "full"
                      : row.features[feature] === "subset"
                        ? "subset"
                        : "—"}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="collab-group-head">{s.credits}</div>
      <ul className="plain">
        {credits.groups.map((group) => (
          <li key={group.license}>
            {group.license}: {group.entries.length}
            <span className="muted">
              {" "}({group.entries.map((e) => e.attribution).join(", ")})
            </span>
          </li>
        ))}
      </ul>
      {credits.warnings.length > 0 && (
        <p className="muted">
          {credits.missingLicense.length} {s.creditsMissing}: {credits.warnings.join("; ")}
        </p>
      )}

      <div className="collab-group-head">
        {s.relink} {missing.path}
      </div>
      <ul className="plain">
        {relink.map((match) => (
          <li key={match.path}>
            <span className="mini">{match.score}</span> {match.path}
            <span className="muted"> — {match.reasons.join(", ")}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
