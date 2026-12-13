#!/usr/bin/env node
// Wave 19 browser proof driver: drives headless Chrome over CDP
// (no dependencies; Node >= 22 global WebSocket + fetch).
// Navigates to the exported bundle self-test page, polls until
// the SELFTEST result appears in the DOM (real time, generous
// timeout — virtual-time-budget proved flaky with wasm fetch),
// then captures a screenshot of the finished player.
//
// Usage: node scripts/web-proof.mjs <chrome> <url> <screenshot.png> <selftest.txt>

import { spawn } from "node:child_process";
import { writeFileSync } from "node:fs";

const [chrome, url, screenshotPath, selftestPath] = process.argv.slice(2);
if (!chrome || !url || !screenshotPath || !selftestPath) {
  console.error("usage: web-proof.mjs <chrome> <url> <screenshot.png> <selftest.txt>");
  process.exit(2);
}

const port = 9333;
const proc = spawn(
  chrome,
  [
    "--headless=new",
    "--no-sandbox",
    "--use-gl=angle",
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--window-size=1100,800",
    `--remote-debugging-port=${port}`,
    "--remote-debugging-address=127.0.0.1",
    "about:blank",
  ],
  { stdio: ["ignore", "ignore", "inherit"] },
);

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function waitForTarget() {
  for (let i = 0; i < 120; i++) {
    try {
      const res = await fetch(`http://127.0.0.1:${port}/json/list`);
      const targets = await res.json();
      const page = targets.find((t) => t.type === "page" && t.webSocketDebuggerUrl);
      if (page) return page.webSocketDebuggerUrl;
    } catch {
      // Chrome not up yet.
    }
    await sleep(500);
  }
  throw new Error("Chrome DevTools endpoint did not come up");
}

async function main() {
  const wsUrl = await waitForTarget();
  const ws = new WebSocket(wsUrl);
  await new Promise((resolve, reject) => {
    ws.onopen = resolve;
    ws.onerror = reject;
  });
  let nextId = 1;
  const pending = new Map();
  ws.onmessage = (event) => {
    const message = JSON.parse(event.data);
    if (message.id && pending.has(message.id)) {
      const { resolve, reject } = pending.get(message.id);
      pending.delete(message.id);
      if (message.error) reject(new Error(JSON.stringify(message.error)));
      else resolve(message.result);
    }
  };
  const call = (method, params = {}) =>
    new Promise((resolve, reject) => {
      const id = nextId++;
      pending.set(id, { resolve, reject });
      ws.send(JSON.stringify({ id, method, params }));
    });

  await call("Page.enable");
  await call("Runtime.enable");
  await call("Emulation.setDeviceMetricsOverride", {
    width: 1100,
    height: 800,
    deviceScaleFactor: 1,
    mobile: false,
  });
  await call("Page.navigate", { url });

  let selftest = "";
  for (let i = 0; i < 240; i++) {
    const evaluated = await call("Runtime.evaluate", {
      expression:
        "document.getElementById('selftest-results')?.textContent || ''",
      returnByValue: true,
    });
    selftest = evaluated?.result?.value || "";
    if (selftest.startsWith("SELFTEST ")) break;
    await sleep(500);
  }
  if (!selftest.startsWith("SELFTEST ")) {
    throw new Error(`self-test did not finish within 120s (got: ${JSON.stringify(selftest)})`);
  }
  console.log(selftest);
  writeFileSync(selftestPath, selftest + "\n");

  // Redraw the restored frame, then let the compositor present it.
  await call("Runtime.evaluate", {
    expression:
      "document.fonts.ready.then(() => { window.__player && window.__player.seek(30); })",
    awaitPromise: true,
    returnByValue: true,
  });
  await sleep(1000);
  const shot = await call("Page.captureScreenshot", { format: "png" });
  writeFileSync(screenshotPath, Buffer.from(shot.data, "base64"));
  console.log(`screenshot: ${screenshotPath}`);
  ws.close();
}

main()
  .then(() => {
    proc.kill("SIGTERM");
    process.exit(0);
  })
  .catch((error) => {
    console.error(error);
    proc.kill("SIGTERM");
    process.exit(1);
  });
