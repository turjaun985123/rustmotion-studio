// Wave 19: Web panel — browser editor mode surface.
// Shows this browser's capability tier, the export-web bundle
// plan, embed code, and an iframe preview of a deployed bundle.
// Honest scope: the editor itself does not run a wasm session;
// the exported player does (docs/WEB.md).

import { useMemo, useState } from "react";
import { translator, type Lang } from "./i18n";
import { NATIVE_VS_WEB, bundlePlan, deepLink, embedCode, selectTier } from "./web";

function probeTier(): { webgpu: boolean; webgl2: boolean; workers: boolean } {
  const webgpu = typeof navigator !== "undefined" && "gpu" in navigator;
  let webgl2 = false;
  try {
    webgl2 = !!document.createElement("canvas").getContext("webgl2");
  } catch {
    webgl2 = false;
  }
  return { webgpu, webgl2, workers: typeof Worker !== "undefined" };
}

export function WebPanel({ lang, projectName }: { lang: Lang; projectName: string }) {
  const t = translator(lang);
  const caps = useMemo(probeTier, []);
  const tier = selectTier(caps.webgpu, caps.webgl2);
  const plan = useMemo(() => bundlePlan(projectName || "web-showcase"), [projectName]);
  const [bundleUrl, setBundleUrl] = useState("");
  const [frame, setFrame] = useState(30);
  const previewUrl = bundleUrl ? deepLink(bundleUrl, frame) : "";

  return (
    <div className="panel-body" data-testid="web-panel">
      <h3>
        {t("web")} — ওয়েব রানটাইম
      </h3>
      <p>
        Tier: <strong>{tier}</strong> (WebGPU {caps.webgpu ? "yes" : "no"} · WebGL2{" "}
        {caps.webgl2 ? "yes" : "no"} · Workers {caps.workers ? "yes" : "no"})
      </p>
      <p>
        <code>{plan.command}</code>
      </p>
      <p>Bundle: {plan.files.join(", ")}</p>
      <label>
        Deployed bundle URL{" "}
        <input
          value={bundleUrl}
          onChange={(event) => setBundleUrl(event.target.value)}
          placeholder="https://example.com/scene/"
          size={42}
        />
      </label>{" "}
      <label>
        Frame{" "}
        <input
          type="number"
          value={frame}
          min={0}
          onChange={(event) => setFrame(Number(event.target.value) || 0)}
          style={{ width: 72 }}
        />
      </label>
      {previewUrl && (
        <>
          <iframe
            title="RustMotion web player preview"
            src={previewUrl}
            sandbox="allow-scripts allow-same-origin"
            style={{ width: "100%", height: 320, border: 0, display: "block", marginTop: 8 }}
          />
          <textarea readOnly rows={3} style={{ width: "100%" }} value={embedCode(bundleUrl)} />
        </>
      )}
      <table>
        <thead>
          <tr>
            <th>Area</th>
            <th>Native</th>
            <th>Web</th>
          </tr>
        </thead>
        <tbody>
          {NATIVE_VS_WEB.map(([area, native, web]) => (
            <tr key={area}>
              <td>{area}</td>
              <td>{native}</td>
              <td>{web}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <ul>
        {plan.notes.map((note) => (
          <li key={note}>{note}</li>
        ))}
      </ul>
    </div>
  );
}
