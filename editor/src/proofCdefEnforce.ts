// Phase H writer 3: real-surface enforcement for E+F
// D13/D15/D20/D36/D44 (docs/mega/h-cdef-cells.md), editor
// mirror of crates/rm-web/src/proof_cdef_enforce.rs.
//
// Phase G counted these five dimensions zero: the logic in
// evidence3EfRemaining was a generic model driven by
// per-workstream profile constants, never enforced on the
// real surface. SurfaceGate is the enforcement layer the
// integrator mounts in front of resolveSurface: every call
// resolves the real plan for the real catalog row, then
// D13 admits/caches measured plan bytes, D15 chains
// provenance over the actual plan, D20 migrates the
// workstream evidence record through catalog cell math,
// D36 queues opt-in telemetry for an explicit sink flush
// (local transport interface; no network claimed), and
// D44 exports only allowlisted keys with real values.
// Denials (unknown workstream, over-budget) have no cache
// or telemetry side effect. 0 cells closed by this branch
// alone; claimed pending wiring + green CI: 5 x 40 = 200.

import {
  WORKSTREAM_ROWS,
  cellFor,
  rowFor,
} from "./evidence2EfCatalog";
import {
  resolveSurface,
  type SurfaceEnv,
  type SurfacePlan,
} from "./evidence2EfSurface";
import { evidenceHash } from "./evidence3EfCells";
import {
  BoundedCache,
  budgetAdmission,
  chainProvenance,
  migrateEvidenceV2toV3,
  profileFor,
  redactRecord,
  telemetryEvent,
  verifyProvenanceChain,
  type ProvenanceInput,
  type ProvenanceRecord,
  type TelemetryEvent,
} from "./evidence3EfRemaining";

export const ENFORCED_DIMENSIONS = [
  "D13",
  "D15",
  "D20",
  "D36",
  "D44",
] as const;
export const TELEMETRY_QUEUE_CAP = 128;

/** Canonical string of the real resolved plan + catalog
 * row: what D13 measures, D15 hashes, the cache stores. */
export function planCanonical(
  ws: string,
  env: SurfaceEnv,
): { plan: SurfacePlan; canonical: string } | null {
  const row = rowFor(ws);
  if (!row) return null;
  const plan = resolveSurface(ws, env);
  const canonical = [
    `ws=${row.id}`,
    `title=${row.title}`,
    `subject=${row.subject}`,
    `panel=${plan.panel}`,
    `role=${plan.aria.role}`,
    `label=${plan.aria.label}`,
    `editable=${row.editable}`,
    `refs=${row.refs.join(",")}`,
    `host=${env.host}`,
    `lang=${env.lang}`,
    `tier=${env.tier ?? "webgl2"}`,
    `session=${env.session ?? false}`,
    `mount=${plan.mount}`,
    `code=${plan.code ?? "OK"}`,
    `dir=${plan.aria.dir}`,
    `rtl=${plan.rtlMirrored}`,
    `motionMs=${plan.motionMs}`,
    `fallback=${plan.fallback}`,
    `keyboard=${plan.keyboard}`,
  ].join(" ");
  return { plan, canonical };
}

export interface EnforcedSurface {
  ws: string;
  mount: SurfacePlan["mount"];
  code: string | null;
  panel: string;
  payloadBytes: number;
  budgetBytes: number;
  cacheKey: string;
  provenanceIndex: number;
  provenanceHash: string;
  planHash: string;
  migratedHash: string;
  telemetryQueued: boolean;
  exportRecord: Record<string, unknown>;
}

export type EnforceResult =
  | { ok: true; value: EnforcedSurface }
  | { ok: false; problems: string[] };

/** Stateful enforcement gate: one per host surface. */
export class SurfaceGate {
  private cache: BoundedCache<string>;
  private provenanceInputs: ProvenanceInput[] = [];
  private telemetryQueue: TelemetryEvent[] = [];
  private dropped = 0;
  private denied = 0;

  constructor(
    private optIn: boolean,
    capEntries = 40,
    capBytes = 256 * 1024,
  ) {
    this.cache = new BoundedCache<string>(capEntries, capBytes);
  }

  cacheStats() {
    return this.cache.stats();
  }
  deniedCount(): number {
    return this.denied;
  }
  telemetryQueued(): number {
    return this.telemetryQueue.length;
  }
  telemetryDropped(): number {
    return this.dropped;
  }
  provenanceChain(): ProvenanceRecord[] {
    return chainProvenance(this.provenanceInputs);
  }

  private appendProvenance(
    ws: string,
    actorRole: string,
    inputHash: string,
  ): ProvenanceRecord {
    const row = rowFor(ws);
    this.provenanceInputs.push({
      ws,
      dim: "D15",
      actorRole,
      inputHash,
      refs: row ? [...row.refs] : [],
    });
    const chain = this.provenanceChain();
    return chain[chain.length - 1] as ProvenanceRecord;
  }

  enforceSurface(
    ws: string,
    env: SurfaceEnv,
    input: {
      actorRole: string;
      extraStateBytes: number;
      durationMs: number;
      rawRecord: Record<string, unknown>;
    },
  ): EnforceResult {
    const profile = profileFor(ws);
    const resolved = planCanonical(ws, env);
    if (!profile || !resolved)
      return {
        ok: false,
        problems: [
          `EF_H_UNKNOWN_WORKSTREAM ${ws}: use E01..E20 or F01..F20`,
        ],
      };
    const { plan, canonical } = resolved;
    const planHash = evidenceHash([canonical, profile.telemetryEvent]);
    const payloadBytes = canonical.length + input.extraStateBytes;
    const admission = budgetAdmission(ws, payloadBytes);
    if (!admission.admitted) {
      this.denied++;
      this.appendProvenance(
        ws,
        input.actorRole,
        evidenceHash([planHash, "denied", String(payloadBytes)]),
      );
      return {
        ok: false,
        problems: [
          `EF_H_BUDGET_EXCEEDED ${ws}: ${payloadBytes}B exceeds ` +
            `D13 budget ${admission.budgetBytes}B`,
        ],
      };
    }
    const d20Cell = cellFor(ws, "D20") as number;
    const migrated = migrateEvidenceV2toV3({
      version: 2,
      ws,
      dim: "D20",
      cell: d20Cell,
    });
    if (!migrated.ok) return { ok: false, problems: [migrated.reason] };
    const migratedHash = evidenceHash([migrated.value.hash, planHash, ws]);
    const cacheKey = `${ws}|${env.host}|${env.tier ?? "webgl2"}|${env.lang}`;
    if (!this.cache.put(cacheKey, canonical, payloadBytes)) {
      this.denied++;
      return {
        ok: false,
        problems: [
          `EF_H_CACHE_REJECTED ${ws}: ${payloadBytes}B does not ` +
            `fit bounded cache`,
        ],
      };
    }
    const provenance = this.appendProvenance(ws, input.actorRole, planHash);
    const outcome =
      plan.mount === "panel"
        ? "ok"
        : plan.mount === "readonly"
          ? "readonly"
          : "blocked";
    let telemetryQueued = false;
    const event = telemetryEvent(ws, {
      optIn: this.optIn,
      durationMs: input.durationMs,
      outcome,
    });
    if (event) {
      if (this.telemetryQueue.length >= TELEMETRY_QUEUE_CAP) {
        this.telemetryQueue.shift();
        this.dropped++;
      }
      this.telemetryQueue.push(event);
      telemetryQueued = true;
    }
    // D44: allowlist-redact caller data, then overwrite
    // identity fields with real plan values (never forged).
    const exportRecord = redactRecord(ws, input.rawRecord);
    if ("ws" in exportRecord) exportRecord.ws = ws;
    if ("code" in exportRecord) exportRecord.code = plan.code ?? "OK";
    if ("cell" in exportRecord)
      exportRecord.cell = cellFor(ws, "D44") as number;
    if (!("ws" in exportRecord)) exportRecord.ws = ws;
    return {
      ok: true,
      value: {
        ws,
        mount: plan.mount,
        code: plan.code,
        panel: plan.panel,
        payloadBytes,
        budgetBytes: admission.budgetBytes,
        cacheKey,
        provenanceIndex: provenance.index,
        provenanceHash: provenance.hash,
        planHash,
        migratedHash,
        telemetryQueued,
        exportRecord,
      },
    };
  }

  /** D36 transport leg: sink-rejected events stay queued;
   * nothing leaves without opt-in (queue stays empty). */
  flushTelemetry(sink: (event: TelemetryEvent) => boolean): {
    delivered: number;
    retained: number;
  } {
    const retained: TelemetryEvent[] = [];
    let delivered = 0;
    for (const event of this.telemetryQueue) {
      if (sink(event)) delivered++;
      else retained.push(event);
    }
    this.telemetryQueue = retained;
    return { delivered, retained: retained.length };
  }
}

/** Claimed-after-wiring cells: 5 dims x 40 workstreams. */
export function claimedCdefCells(): {
  ws: string;
  dim: string;
  cell: number;
}[] {
  const out: { ws: string; dim: string; cell: number }[] = [];
  for (const row of WORKSTREAM_ROWS)
    for (const dim of ENFORCED_DIMENSIONS)
      out.push({ ws: row.id, dim, cell: cellFor(row.id, dim) as number });
  return out;
}

export interface TutorialStep {
  step: string;
  ok: boolean;
  detail: string;
}

/** Executed tutorial: every step runs the real gate for
 * this workstream and reports the measured outcome. */
export function runEfTutorial(ws: string): TutorialStep[] {
  const row = rowFor(ws);
  if (!row) throw new Error(`unknown workstream ${ws}`);
  const env: SurfaceEnv = {
    host: "tauri",
    lang: "en",
    session: true,
    tier: "webgl2",
  };
  const gate = new SurfaceGate(true);
  const enforced = gate.enforceSurface(ws, env, {
    actorRole: "tutorial",
    extraStateBytes: 128,
    durationMs: 42,
    rawRecord: { ws, sceneText: "secret", path: "/home/x" },
  });
  if (!enforced.ok) throw new Error(enforced.problems.join("; "));
  const done = enforced.value;
  const steps: TutorialStep[] = [
    {
      step: `resolve ${ws} (${row.title}) in the editor host`,
      ok: done.panel === row.panel && done.mount === "panel",
      detail: `panel=${done.panel} mount=panel`,
    },
    {
      step: "D13 plan state admitted within budget and cached",
      ok:
        done.payloadBytes <= done.budgetBytes &&
        gate.cacheStats().entries === 1,
      detail: `${done.payloadBytes}B of ${done.budgetBytes}B`,
    },
    {
      step: "D15 provenance chain verifies",
      ok: verifyProvenanceChain(gate.provenanceChain()).length === 0,
      detail: `index=${done.provenanceIndex} hash=${done.provenanceHash}`,
    },
    {
      step: "D20 evidence migrated v2 -> v3 bound to plan",
      ok: done.migratedHash.length > 0,
      detail: done.migratedHash,
    },
  ];
  let delivered = 0;
  const flush = gate.flushTelemetry(() => {
    delivered++;
    return true;
  });
  steps.push(
    {
      step: "D36 opt-in telemetry flushed to local sink",
      ok: done.telemetryQueued && flush.delivered === 1 && delivered === 1,
      detail: `delivered=${flush.delivered} retained=${flush.retained}`,
    },
    {
      step: "D44 export redacts scene text and paths",
      ok: !("sceneText" in done.exportRecord) &&
        !("path" in done.exportRecord),
      detail: `export keys=${Object.keys(done.exportRecord).join(",")}`,
    },
  );
  const over = gate.enforceSurface(ws, env, {
    actorRole: "tutorial",
    extraStateBytes: 32 * 1024 * 1024,
    durationMs: 42,
    rawRecord: {},
  });
  steps.push({
    step: "D13 over-budget state is denied, not stored",
    ok: !over.ok && gate.deniedCount() === 1,
    detail: over.ok ? "admitted?!" : over.problems.join("; "),
  });
  const optOut = new SurfaceGate(false);
  const quiet = optOut.enforceSurface(ws, env, {
    actorRole: "tutorial",
    extraStateBytes: 0,
    durationMs: 42,
    rawRecord: {},
  });
  steps.push({
    step: "D36 without opt-in no event exists",
    ok: quiet.ok && !quiet.value.telemetryQueued &&
      optOut.telemetryQueued() === 0,
    detail: "queue empty",
  });
  return steps;
}

/** Whole-surface audit: all 40 in the editor host, then
 * sessionless browser (editable surfaces degrade readonly
 * through the same gate). Empty = invariants held. */
export function auditCdefEnforcement(): string[] {
  const problems: string[] = [];
  const cells = claimedCdefCells();
  if (cells.length !== 200)
    problems.push(`claimed cells ${cells.length} != 200`);
  if (new Set(cells.map((c) => c.cell)).size !== 200)
    problems.push("claimed cells are not unique");
  const gate = new SurfaceGate(true);
  const tauri: SurfaceEnv = {
    host: "tauri",
    lang: "en",
    session: true,
    tier: "webgl2",
  };
  const browser: SurfaceEnv = {
    host: "browser",
    lang: "bn",
    reducedMotion: true,
    session: false,
    tier: "webgl2",
  };
  for (const row of WORKSTREAM_ROWS) {
    const done = gate.enforceSurface(row.id, tauri, {
      actorRole: "audit",
      extraStateBytes: 0,
      durationMs: 10,
      rawRecord: { ws: row.id },
    });
    if (!done.ok)
      problems.push(`${row.id} tauri denied: ${done.problems.join("; ")}`);
    else if (done.value.mount !== "panel")
      problems.push(`${row.id} tauri mount ${done.value.mount} != panel`);
    const web = gate.enforceSurface(row.id, browser, {
      actorRole: "audit",
      extraStateBytes: 0,
      durationMs: 10,
      rawRecord: { ws: row.id },
    });
    if (!web.ok)
      problems.push(`${row.id} browser denied: ${web.problems.join("; ")}`);
    else if (row.editable && web.value.mount === "panel")
      problems.push(`${row.id} editable stayed panel without session`);
  }
  const stats = gate.cacheStats();
  if (stats.entries > 40 || stats.bytes > 256 * 1024)
    problems.push(`cache unbounded: ${JSON.stringify(stats)}`);
  problems.push(...verifyProvenanceChain(gate.provenanceChain()));
  if (gate.telemetryQueued() !== 80)
    problems.push(`telemetry queued ${gate.telemetryQueued()} != 80`);
  return problems.sort();
}
