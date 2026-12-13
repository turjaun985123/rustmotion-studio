// Wave 18 asset pipeline pure-logic tests. Deterministic:
// no clocks, no randomness, no filesystem.
import { describe, expect, it } from "vitest";
import {
  INTERCHANGE_FEATURES,
  INTERCHANGE_MATRIX,
  OVERSIZE_BYTES,
  buildCreditsManifest,
  buildImportPlan,
  buildUsageReport,
  creditsMarkdown,
  detectFormat,
  fidelitySummary,
  interchangeRow,
  planImageDerivative,
  rankRelinkCandidates,
  stemSimilarity,
} from "./assets";

const bytes = (...values: number[]) => new Uint8Array(values);
const text = (s: string) => new TextEncoder().encode(s);

describe("format detection by extension", () => {
  it("classifies models and scenes with honest support levels", () => {
    expect(detectFormat("fox.glb")).toMatchObject({ format: "glb", kind: "model", supported: "full" });
    expect(detectFormat("fox.gltf")).toMatchObject({ format: "gltf", supported: "full" });
    expect(detectFormat("lantern.obj")).toMatchObject({ format: "obj", supported: "subset" });
    expect(detectFormat("lantern.mtl")).toMatchObject({ format: "mtl", kind: "model" });
    expect(detectFormat("scene.usda")).toMatchObject({ format: "usda", kind: "scene", supported: "subset" });
    expect(detectFormat("scene.usd")).toMatchObject({ format: "usd", kind: "scene" });
    expect(detectFormat("scene.usdz")).toMatchObject({ format: "usdz", kind: "scene", supported: "subset" });
    expect(detectFormat("print.stl")).toMatchObject({ format: "stl", supported: "subset" });
    expect(detectFormat("scan.ply")).toMatchObject({ format: "ply", supported: "subset" });
  });

  it("fbx and alembic are typed-unsupported, not unknown", () => {
    expect(detectFormat("hero.fbx")).toMatchObject({ format: "fbx", supported: "typed-unsupported" });
    expect(detectFormat("hero.fbx").note).toMatch(/glTF/);
    expect(detectFormat("cache.abc")).toMatchObject({ format: "alembic", supported: "typed-unsupported" });
  });

  it("classifies image, audio, font, video and archive kinds", () => {
    for (const [name, kind] of [
      ["a.png", "image"], ["a.jpg", "image"], ["a.jpeg", "image"],
      ["a.webp", "image"], ["a.gif", "image"], ["a.bmp", "image"],
      ["a.ktx2", "image"], ["a.svg", "image"],
      ["a.wav", "audio"], ["a.mp3", "audio"], ["a.ogg", "audio"], ["a.flac", "audio"],
      ["a.ttf", "font"], ["a.otf", "font"], ["a.woff2", "font"],
      ["a.mp4", "video"], ["a.mov", "video"],
      ["a.zip", "archive"], ["a.tar", "archive"],
    ] as const) {
      expect(detectFormat(name).kind, name).toBe(kind);
    }
    expect(detectFormat("a.jpg").format).toBe("jpeg");
    expect(detectFormat("pack.tar.gz")).toMatchObject({ format: "tar.gz", kind: "archive" });
    expect(detectFormat("walk.json")).toMatchObject({ format: "lottie", supported: "subset" });
  });

  it("unknown extensions and extensionless names are unknown", () => {
    expect(detectFormat("mystery.xyz")).toMatchObject({ format: "xyz", kind: "unknown", supported: "unknown", via: "none" });
    expect(detectFormat("README")).toMatchObject({ format: "unknown", supported: "unknown" });
    expect(detectFormat("FOX.GLB").format).toBe("glb"); // case-insensitive
  });
});

describe("format detection by magic bytes", () => {
  it("recognises binary signatures without an extension", () => {
    expect(detectFormat("blob", text("glTF\x02\x00\x00\x00")).format).toBe("glb");
    expect(detectFormat("blob", bytes(0x89, 0x50, 0x4e, 0x47, 0x0d)).format).toBe("png");
    expect(detectFormat("blob", bytes(0xff, 0xd8, 0xff, 0xe0)).format).toBe("jpeg");
    expect(detectFormat("blob", text("GIF89a")).format).toBe("gif");
    expect(detectFormat("blob", text("BMxxxx")).format).toBe("bmp");
    expect(detectFormat("blob", text("OggSxxxx")).format).toBe("ogg");
    expect(detectFormat("blob", text("fLaCxxxx")).format).toBe("flac");
    expect(detectFormat("blob", text("ID3xxxx")).format).toBe("mp3");
    expect(detectFormat("blob", bytes(0x50, 0x4b, 0x03, 0x04)).format).toBe("zip");
    expect(detectFormat("blob", text("Kaydara FBX Binary  ")).format).toBe("fbx");
    expect(detectFormat("blob", text("OTTOxxxx")).format).toBe("otf");
    expect(detectFormat("blob", text("wOF2xxxx")).format).toBe("woff2");
    expect(detectFormat("blob", bytes(0x00, 0x01, 0x00, 0x00)).format).toBe("ttf");
    expect(detectFormat("blob", bytes(0xab, 0x4b, 0x54, 0x58, 0x20, 0x32, 0x30, 0xbb)).format).toBe("ktx2");
  });

  it("disambiguates RIFF containers and ftyp brands", () => {
    expect(detectFormat("a.bin", text("RIFF\x24\x00\x00\x00WEBP")).format).toBe("webp");
    expect(detectFormat("a.bin", text("RIFF\x24\x00\x00\x00WAVE")).format).toBe("wav");
    expect(detectFormat("a.bin", text("\x00\x00\x00\x18ftypisom")).format).toBe("mp4");
    expect(detectFormat("a.bin", text("\x00\x00\x00\x18ftypqt  ")).format).toBe("mov");
  });

  it("sniffs text formats: svg, usda, ply, mtl, obj, lottie, gltf", () => {
    expect(detectFormat("a.bin", text('<svg xmlns="x"></svg>')).format).toBe("svg");
    expect(detectFormat("a.bin", text("#usda 1.0\n")).format).toBe("usda");
    expect(detectFormat("a.bin", text("ply\nformat ascii 1.0\n")).format).toBe("ply");
    expect(detectFormat("a.bin", text("newmtl wood\nKd 1 1 1\n")).format).toBe("mtl");
    expect(detectFormat("a.bin", text("v 0 0 0\nvn 0 1 0\nf 1 2 3\n")).format).toBe("obj");
    expect(detectFormat("a.json", text('{"v":"5.7","fr":30,"layers":[]}')).format).toBe("lottie");
    expect(detectFormat("a.json", text('{"asset":{"version":"2.0"}}')).format).toBe("gltf");
  });

  it("signature wins over a lying extension and flags mismatch", () => {
    const lying = detectFormat("photo.png", text("glTF\x02\x00\x00\x00"));
    expect(lying).toMatchObject({ format: "glb", mismatch: true, via: "magic" });
    expect(lying.note).toMatch(/signature wins/);
    const honest = detectFormat("fox.glb", text("glTF\x02\x00\x00\x00"));
    expect(honest).toMatchObject({ format: "glb", mismatch: false, via: "extension+magic" });
    // A .usdz is a zip container: not a mismatch.
    const usdz = detectFormat("scene.usdz", bytes(0x50, 0x4b, 0x03, 0x04));
    expect(usdz).toMatchObject({ format: "usdz", mismatch: false });
  });
});

describe("import plan", () => {
  const inventory = [
    { path: "assets/Fox.glb", sha256: "aaa", kind: "model" },
    { path: "assets/badge.png", sha256: "bbb", kind: "image" },
  ];

  it("imports new files under assets/ in deterministic name order", () => {
    const plan = buildImportPlan(
      [
        { name: "zeta.wav", size: 100, sha256: "z1" },
        { name: "alpha.glb", size: 200, sha256: "a9" },
      ],
      inventory,
    );
    expect(plan.entries.map((e) => e.name)).toEqual(["alpha.glb", "zeta.wav"]);
    expect(plan.entries.map((e) => e.destination)).toEqual(["assets/alpha.glb", "assets/zeta.wav"]);
    expect(plan.counts).toMatchObject({ import: 2 });
    expect(plan.importBytes).toBe(300);
    expect(plan.totalBytes).toBe(300);
    // Same inputs, shuffled: identical plan.
    const again = buildImportPlan(
      [
        { name: "alpha.glb", size: 200, sha256: "a9" },
        { name: "zeta.wav", size: 100, sha256: "z1" },
      ],
      inventory,
    );
    expect(again).toEqual(plan);
  });

  it("dedupes by hash against inventory and within the batch", () => {
    const plan = buildImportPlan(
      [
        { name: "copy-of-fox.glb", size: 10, sha256: "aaa" },
        { name: "new.glb", size: 10, sha256: "new1" },
        { name: "zz-new-copy.glb", size: 10, sha256: "new1" },
      ],
      inventory,
    );
    const byName = new Map(plan.entries.map((e) => [e.name, e]));
    expect(byName.get("copy-of-fox.glb")).toMatchObject({
      action: "dedupe", dedupeOf: "assets/Fox.glb", destination: "assets/Fox.glb",
    });
    expect(byName.get("new.glb")?.action).toBe("import");
    expect(byName.get("zz-new-copy.glb")).toMatchObject({
      action: "dedupe", dedupeOf: "assets/new.glb",
    });
    expect(plan.counts.dedupe).toBe(2);
    expect(plan.importBytes).toBe(10);
  });

  it("name collision with a different hash is a conflict with a proposed rename", () => {
    const plan = buildImportPlan(
      [{ name: "badge.png", size: 10, sha256: "different" }],
      inventory,
    );
    expect(plan.entries[0].action).toBe("conflict");
    expect(plan.entries[0].destination).toBe("assets/badge-2.png");
    expect(plan.entries[0].warnings.join(" ")).toMatch(/different hash/);
    // Unverified hash collision is also a conflict, never an overwrite.
    const unverified = buildImportPlan([{ name: "Fox.glb", size: 10 }], inventory);
    expect(unverified.entries[0].action).toBe("conflict");
    expect(unverified.entries[0].warnings.join(" ")).toMatch(/unverified/);
  });

  it("quarantines traversal, absolute paths and empty files", () => {
    const plan = buildImportPlan(
      [
        { name: "../evil.png", size: 10 },
        { name: "/etc/passwd.png", size: 10 },
        { name: "..\\evil.glb", size: 10 },
        { name: "empty.glb", size: 0 },
      ],
      inventory,
    );
    expect(plan.counts.quarantine).toBe(4);
    expect(plan.entries.every((e) => e.destination === null)).toBe(true);
    expect(plan.entries[0].warnings.join(" ")).toMatch(/traversal|empty/);
  });

  it("unsupported and unknown formats are refused with the typed note", () => {
    const plan = buildImportPlan(
      [
        { name: "hero.fbx", size: 10 },
        { name: "mystery.xyz", size: 10 },
      ],
      inventory,
    );
    expect(plan.counts.unsupported).toBe(2);
    expect(plan.entries.find((e) => e.name === "hero.fbx")?.warnings.join(" "))
      .toMatch(/convert to glTF/);
  });

  it("warns on oversize but still stages the import", () => {
    const plan = buildImportPlan(
      [{ name: "huge.wav", size: OVERSIZE_BYTES + 1, sha256: "big" }],
      inventory,
    );
    expect(plan.entries[0].action).toBe("import");
    expect(plan.entries[0].warnings.join(" ")).toMatch(/oversize/);
    const atLimit = buildImportPlan(
      [{ name: "huge.wav", size: OVERSIZE_BYTES, sha256: "big" }],
      inventory,
    );
    expect(atLimit.entries[0].warnings).toEqual([]);
  });

  it("archives import with a staging warning; destRoot is honoured", () => {
    const plan = buildImportPlan(
      [{ name: "props.zip", size: 10, sha256: "zip1" }],
      [],
      { destRoot: "project/assets/" },
    );
    expect(plan.entries[0]).toMatchObject({ action: "import", destination: "project/assets/props.zip" });
    expect(plan.entries[0].warnings.join(" ")).toMatch(/archive/);
  });
});

describe("relink ranking", () => {
  const missing = { path: "assets/fox-hero.glb", sha256: "aaa" };
  const candidates = [
    { path: "downloads/unrelated.wav" },
    { path: "assets/fox-hero-v2.glb" },
    { path: "backup/fox-hero.glb" },
    { path: "elsewhere/copy.glb", sha256: "aaa" },
    { path: "assets/fox-hero.obj" },
    { path: "assets/other.glb" },
  ];

  it("orders hash > basename > stem > similar stem > same extension", () => {
    const ranked = rankRelinkCandidates(missing, candidates, 10);
    expect(ranked.map((r) => r.path)).toEqual([
      "elsewhere/copy.glb",
      "backup/fox-hero.glb",
      "assets/fox-hero.obj",
      "assets/fox-hero-v2.glb",
      "assets/other.glb",
    ]);
    expect(ranked[0]).toMatchObject({ score: 100 });
    expect(ranked[0].reasons).toContain("exact sha256 match");
    expect(ranked[1].reasons).toContain("same basename");
    // Unrelated audio file scores zero and is excluded.
    expect(ranked.some((r) => r.path.endsWith(".wav"))).toBe(false);
  });

  it("respects the limit and breaks ties by path", () => {
    const ranked = rankRelinkCandidates(
      { path: "assets/a.glb" },
      [{ path: "z/b.glb" }, { path: "a/b.glb" }, { path: "m/b.glb" }],
      2,
    );
    expect(ranked.map((r) => r.path)).toEqual(["a/b.glb", "m/b.glb"]);
    expect(rankRelinkCandidates(missing, [])).toEqual([]);
  });

  it("stem similarity is bounded and symmetric-ish", () => {
    expect(stemSimilarity("fox", "fox")).toBe(1);
    expect(stemSimilarity("fox-hero", "fox-hero-v2")).toBeGreaterThan(0.5);
    expect(stemSimilarity("fox", "zzzzzz")).toBeLessThan(0.4);
    expect(stemSimilarity("", "fox")).toBe(0);
  });
});

describe("credits manifest", () => {
  const assets = [
    { path: "assets/fox.glb", license: "CC-BY 4.0", author: "Studio Example", source: "example.org/fox" },
    { path: "assets/badge.png", license: "MIT", author: "Icon Maker" },
    { path: "audio/music.wav", license: "cc-by 4.0", attribution: "Music by Someone" },
    { path: "assets/lantern.obj" },
    { path: "assets/rock.glb", license: "CC-BY 4.0" },
  ];

  it("groups by license case-insensitively, Unknown last", () => {
    const manifest = buildCreditsManifest(assets);
    expect(manifest.total).toBe(5);
    expect(manifest.groups.map((g) => g.license)).toEqual(["CC-BY 4.0", "MIT", "Unknown"]);
    expect(manifest.groups[0].entries).toHaveLength(3);
    expect(manifest.missingLicense).toEqual(["assets/lantern.obj"]);
  });

  it("warns on missing license and missing required attribution", () => {
    const manifest = buildCreditsManifest(assets);
    expect(manifest.warnings.join("\n")).toMatch(/lantern\.obj: no license/);
    expect(manifest.warnings.join("\n")).toMatch(/rock\.glb: license CC-BY 4\.0 requires attribution/);
    // Attribution falls back to author, then basename — never empty.
    const fox = manifest.groups[0].entries.find((e) => e.path.endsWith("fox.glb"));
    expect(fox?.attribution).toBe("Studio Example");
  });

  it("renders markdown credits with a warnings section", () => {
    const md = creditsMarkdown(buildCreditsManifest(assets));
    expect(md).toContain("# Credits");
    expect(md).toContain("## CC-BY 4.0");
    expect(md).toContain("Studio Example — assets/fox.glb (example.org/fox)");
    expect(md).toContain("## Warnings");
    expect(creditsMarkdown(buildCreditsManifest([]))).toBe("# Credits\n");
  });
});

describe("usage report", () => {
  it("splits used, unreferenced and missing with merged referrers", () => {
    const report = buildUsageReport(
      ["assets/fox.glb", "assets/badge.png", "assets/unused.obj"],
      [
        { assetPath: "assets/fox.glb", usedBy: ["scene-1"] },
        { assetPath: "./assets/fox.glb", usedBy: ["scene-2", "scene-1"] },
        { assetPath: "assets/badge.png", usedBy: ["layer-1"] },
        { assetPath: "assets/gone.glb", usedBy: ["scene-1"] },
      ],
    );
    expect(report.used).toEqual([
      { path: "assets/badge.png", usedBy: ["layer-1"] },
      { path: "assets/fox.glb", usedBy: ["scene-1", "scene-2"] },
    ]);
    expect(report.unreferenced).toEqual(["assets/unused.obj"]);
    expect(report.missing).toEqual([{ path: "assets/gone.glb", usedBy: ["scene-1"] }]);
    expect(report.counts).toEqual({ used: 2, unreferenced: 1, missing: 1 });
  });

  it("accepts AssetInfo-shaped inventory and empty inputs", () => {
    expect(buildUsageReport([], [])).toMatchObject({
      used: [], unreferenced: [], missing: [],
    });
    const report = buildUsageReport([{ path: "a.png" }], []);
    expect(report.unreferenced).toEqual(["a.png"]);
  });
});

describe("interchange matrix", () => {
  it("covers every feature for every row", () => {
    for (const row of INTERCHANGE_MATRIX) {
      expect(Object.keys(row.features).sort()).toEqual([...INTERCHANGE_FEATURES].sort());
    }
  });

  it("matches the honest scope per format", () => {
    const glb = interchangeRow("glb");
    expect(glb?.features).toMatchObject({
      mesh: "full", skin: "full", morph: "full", animation: "full",
      camera: "full", light: "subset",
    });
    expect(interchangeRow("gltf")?.format).toBe("glb");
    expect(interchangeRow("obj")?.features).toMatchObject({
      mesh: "full", material: "subset", skin: "none", animation: "none",
    });
    expect(interchangeRow("usdz")?.features).toMatchObject({
      mesh: "full", animation: "subset", skin: "none",
    });
    expect(interchangeRow("stl")?.features.mesh).toBe("full");
    expect(fidelitySummary(interchangeRow("stl")!)).toEqual({ full: 1, subset: 0, none: 7 });
    expect(interchangeRow("svg")?.supported).toBe("subset");
    expect(interchangeRow("lottie")?.features.animation).toBe("subset");
  });

  it("typed-unsupported formats claim no fidelity at all", () => {
    for (const format of ["fbx", "alembic", "abc"]) {
      const row = interchangeRow(format);
      expect(row?.supported).toBe("typed-unsupported");
      expect(Object.values(row!.features).every((f) => f === "none")).toBe(true);
    }
    expect(interchangeRow("png")).toBeNull();
  });

  it("matrix support levels agree with format detection", () => {
    for (const row of INTERCHANGE_MATRIX) {
      const ext = row.format === "alembic" ? "abc" : row.format;
      expect(detectFormat(`asset.${ext}`).supported, row.format).toBe(row.supported);
    }
  });
});

describe("image derivative policy", () => {
  it("native keeps resolution, ktx2 with a full mip ladder", () => {
    const plan = planImageDerivative({ width: 4096, height: 2048 }, "native");
    expect(plan).toMatchObject({
      width: 4096, height: 2048, format: "ktx2",
      generateMips: true, mipLevels: 13, maxDimension: 4096,
    });
  });

  it("web caps at 2048 as webp without mips, preserving aspect", () => {
    const plan = planImageDerivative({ width: 4096, height: 2048, hasAlpha: true }, "web");
    expect(plan).toMatchObject({
      width: 2048, height: 1024, format: "webp",
      generateMips: false, mipLevels: 1,
    });
    expect(plan.notes.join(" ")).toMatch(/alpha preserved/);
  });

  it("low-resource caps at 512 with mips; never upscales small images", () => {
    expect(planImageDerivative({ width: 4000, height: 1000 }, "low-resource"))
      .toMatchObject({ width: 512, height: 128, format: "ktx2", mipLevels: 10 });
    const small = planImageDerivative({ width: 256, height: 256 }, "web");
    expect(small).toMatchObject({ width: 256, height: 256, maxDimension: 256 });
    expect(small.notes.join(" ")).toMatch(/never upscaled/);
  });

  it("rejects invalid dimensions", () => {
    expect(() => planImageDerivative({ width: 0, height: 10 }, "web")).toThrow(RangeError);
    expect(() => planImageDerivative({ width: Number.NaN, height: 10 }, "native")).toThrow(RangeError);
  });
});
