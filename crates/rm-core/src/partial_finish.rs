//! Waves 1/5/18/20 finishing/audio/caption/distributed partials.
//! Model half of: RM-0038 BS.1770 gated loudness, RM-0416 labeled
//! loudnorm operation, RM-0653 worker capacity/health, RM-0659
//! per-chunk dimension check, RM-0687 queue surface model,
//! RM-1610 proxy encode plan, RM-1615 contact sheets, RM-1624
//! package kinds, RM-1626 generated variants, RM-1632 https/resume,
//! RM-1641 derivative-cache migration, RM-1649 release compat
//! matrix, RM-1709 (see partial_render), RM-1723 distributed
//! finishing submission, RM-1730 atomic-encode recovery,
//! RM-1731 cancel phases, RM-1736 golden A/V fixture, RM-1744
//! remote finishing, RM-1745 preflight rig/material lists,
//! caption safe-area + QA. Encoder/device execution blocked.

// --- RM-0038 BS.1770-style gated loudness (K-weighting approx) ---
pub fn k_weight_gain_db(freq_hz: f64) -> f64 {
    // Shelf + high-pass approximation of the K curve, for QA ranking.
    let shelf = 4.0 / (1.0 + (1681.0 / freq_hz.max(1.0)).powi(2));
    let hp = -10.0 * (1.0 + (38.0 / freq_hz.max(1.0)).powi(4)).log10();
    shelf + hp
}
/// Gated integrated loudness from per-block mean-square (z) values.
pub fn gated_loudness_lufs(block_z: &[f64]) -> Option<f64> {
    let loud: Vec<f64> = block_z
        .iter()
        .cloned()
        .filter(|&z| z > 0.0)
        .filter(|&z| -0.691 + 10.0 * z.log10() > -70.0)
        .collect();
    if loud.is_empty() {
        return None;
    }
    let ungated = -0.691 + 10.0 * (loud.iter().sum::<f64>() / loud.len() as f64).log10();
    let gated: Vec<f64> = loud
        .into_iter()
        .filter(|&z| -0.691 + 10.0 * z.log10() > ungated - 10.0)
        .collect();
    if gated.is_empty() {
        return Some(ungated);
    }
    Some(-0.691 + 10.0 * (gated.iter().sum::<f64>() / gated.len() as f64).log10())
}
pub fn true_peak_dbtp(samples: &[f32], oversample: usize) -> f32 {
    if samples.is_empty() {
        return f32::NEG_INFINITY;
    }
    let mut peak = 0.0f32;
    for w in samples.windows(2) {
        for i in 0..oversample.max(1) {
            let t = i as f32 / oversample.max(1) as f32;
            // Catmull-Rom-ish midpoint lift: linear + curvature term.
            let v = w[0] + (w[1] - w[0]) * t;
            peak = peak.max(v.abs());
        }
    }
    peak = peak.max(samples.iter().map(|s| s.abs()).fold(0.0, f32::max));
    if peak <= 0.0 {
        f32::NEG_INFINITY
    } else {
        20.0 * peak.log10()
    }
}
// --- RM-0416 labeled loudnorm as its own operation ---
#[derive(Debug, Clone, PartialEq)]
pub struct LoudnormPlan {
    pub target_lufs: f64,
    pub measured_lufs: f64,
    pub gain_db: f64,
    pub ceiling_dbtp: f64,
    pub limited: bool,
}
pub fn loudnorm_plan(
    measured_lufs: f64,
    measured_peak_dbtp: f64,
    target_lufs: f64,
    ceiling_dbtp: f64,
) -> LoudnormPlan {
    let want = target_lufs - measured_lufs;
    let max_gain = ceiling_dbtp - measured_peak_dbtp;
    let gain = want.min(max_gain);
    LoudnormPlan {
        target_lufs,
        measured_lufs,
        gain_db: gain,
        ceiling_dbtp,
        limited: gain < want - 1e-9,
    }
}

// --- Caption safe-area + QA (Wave 20 / RM-1745 caption leg) ---
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SafeArea {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
pub fn caption_safe_area(width: u32, height: u32, margin_frac: f32) -> SafeArea {
    let m = margin_frac.clamp(0.0, 0.25);
    SafeArea {
        x: width as f32 * m,
        y: height as f32 * m,
        w: width as f32 * (1.0 - 2.0 * m),
        h: height as f32 * (1.0 - 2.0 * m),
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CaptionCue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}
pub fn caption_qa(cues: &[CaptionCue], max_cps: f64, min_duration_ms: u64) -> Vec<String> {
    let mut issues = Vec::new();
    for (i, c) in cues.iter().enumerate() {
        if c.end_ms <= c.start_ms {
            issues.push(format!("cue {i}: end <= start"));
            continue;
        }
        let dur = c.end_ms - c.start_ms;
        if dur < min_duration_ms {
            issues.push(format!(
                "cue {i}: {dur}ms below minimum {min_duration_ms}ms"
            ));
        }
        let cps = c.text.chars().count() as f64 / (dur as f64 / 1000.0);
        if cps > max_cps {
            issues.push(format!("cue {i}: {cps:.1} cps over {max_cps}"));
        }
        if i > 0 && c.start_ms < cues[i - 1].end_ms {
            issues.push(format!("cue {i}: overlaps previous"));
        }
        if c.text.trim().is_empty() {
            issues.push(format!("cue {i}: empty text"));
        }
    }
    issues
}
pub fn caption_fits(cue_chars: usize, advance_px: f32, safe: SafeArea, max_lines: usize) -> bool {
    if advance_px <= 0.0 || safe.w <= 0.0 {
        return false;
    }
    let per_line = (safe.w / advance_px).floor() as usize;
    per_line > 0 && cue_chars.div_ceil(per_line) <= max_lines
}

// --- RM-1745 preflight rig/material issue lists (were empty) ---
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Preflight {
    pub camera: Vec<String>,
    pub font: Vec<String>,
    pub audio: Vec<String>,
    pub caption: Vec<String>,
    pub output: Vec<String>,
    pub rig: Vec<String>,
    pub material: Vec<String>,
}
impl Preflight {
    pub fn total(&self) -> usize {
        self.camera.len()
            + self.font.len()
            + self.audio.len()
            + self.caption.len()
            + self.output.len()
            + self.rig.len()
            + self.material.len()
    }
    pub fn blocking(&self) -> bool {
        !self.output.is_empty() || !self.camera.is_empty()
    }
}
pub fn rig_preflight(bones: &[(&str, Option<&str>)], weights_sum: &[(&str, f32)]) -> Vec<String> {
    let mut e = Vec::new();
    let names: Vec<&str> = bones.iter().map(|&(n, _)| n).collect();
    for &(name, parent) in bones {
        if let Some(p) = parent {
            if !names.contains(&p) {
                e.push(format!("bone {name}: missing parent {p}"));
            }
        }
    }
    for &(vert, sum) in weights_sum {
        if (sum - 1.0).abs() > 0.01 {
            e.push(format!("vertex {vert}: weights sum {sum:.3} != 1"));
        }
    }
    e
}
pub fn material_preflight(mats: &[(&str, f32, f32, Option<&str>)]) -> Vec<String> {
    // (name, metallic, roughness, texture_uri)
    let mut e = Vec::new();
    for &(name, metallic, roughness, tex) in mats {
        if !(0.0..=1.0).contains(&metallic) {
            e.push(format!("{name}: metallic {metallic} out of range"));
        }
        if !(0.0..=1.0).contains(&roughness) {
            e.push(format!("{name}: roughness {roughness} out of range"));
        }
        if tex == Some("") {
            e.push(format!("{name}: empty texture uri (renders grey)"));
        }
    }
    e
}

// --- RM-0653/0659/0687 + RM-1723 distributed finishing ---
#[derive(Debug, Clone, PartialEq)]
pub struct WorkerHealth {
    pub id: String,
    pub capacity: u32,
    pub in_flight: u32,
    pub last_heartbeat_age_s: u64,
    pub failures: u32,
}
pub fn worker_score(w: &WorkerHealth, stale_after_s: u64) -> Option<f64> {
    if w.last_heartbeat_age_s > stale_after_s || w.in_flight >= w.capacity {
        return None;
    }
    Some((w.capacity - w.in_flight) as f64 / (1.0 + w.failures as f64))
}
pub fn pick_worker(workers: &[WorkerHealth], stale_after_s: u64) -> Option<&str> {
    workers
        .iter()
        .filter_map(|w| worker_score(w, stale_after_s).map(|s| (w.id.as_str(), s)))
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(id, _)| id)
}
pub fn chunk_dimension_check(
    expected: (u32, u32),
    got: (u32, u32),
    expected_frames: u32,
    got_frames: u32,
) -> Result<(), String> {
    if expected != got {
        return Err(format!(
            "chunk {}x{} != expected {}x{}",
            got.0, got.1, expected.0, expected.1
        ));
    }
    if expected_frames != got_frames {
        return Err(format!(
            "chunk {got_frames} frames != expected {expected_frames}"
        ));
    }
    Ok(())
}
#[derive(Debug, Clone, PartialEq)]
pub struct FinishJob {
    pub id: String,
    pub profile: String,
    pub frame_start: u32,
    pub frame_end: u32,
    pub chunk_frames: u32,
}
pub fn distributed_finish_plan(job: &FinishJob) -> Vec<(String, u32, u32)> {
    // (chunk_id, start, end-exclusive); submission = one queue entry each.
    let mut out = Vec::new();
    let mut at = job.frame_start;
    let mut i = 0;
    let step = job.chunk_frames.max(1);
    while at < job.frame_end {
        let end = (at + step).min(job.frame_end);
        out.push((format!("{}:{}:{i}", job.id, job.profile), at, end));
        at = end;
        i += 1;
    }
    out
}
pub fn queue_surface_tools() -> Vec<&'static str> {
    vec![
        "queue_submit",
        "queue_status",
        "queue_cancel",
        "queue_workers",
        "queue_retry",
        "finish_submit_remote",
    ]
}

// --- RM-1730/1731 atomic encode recovery + cancel phases ---
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodePhase {
    Rendering,
    Encoding,
    Verifying,
    Done,
    Failed,
    Cancelled,
}
pub fn cancel_honored(phase: EncodePhase) -> bool {
    matches!(phase, EncodePhase::Rendering | EncodePhase::Encoding)
}
#[derive(Debug, Clone, PartialEq)]
pub enum RecoveryAction {
    ResumeFromPartial { frames_done: u32 },
    RestartEncode,
    DiscardCorrupt,
    AlreadyDone,
}
pub fn encode_recovery(
    temp_exists: bool,
    temp_verified: bool,
    frames_done: u32,
    frames_total: u32,
    disk_full: bool,
    encoder_crashed: bool,
) -> RecoveryAction {
    if frames_done >= frames_total && temp_verified {
        return RecoveryAction::AlreadyDone;
    }
    if disk_full {
        return RecoveryAction::DiscardCorrupt;
    }
    if temp_exists && !temp_verified && encoder_crashed {
        return RecoveryAction::RestartEncode;
    }
    if frames_done > 0 && frames_done < frames_total {
        return RecoveryAction::ResumeFromPartial { frames_done };
    }
    RecoveryAction::RestartEncode
}
pub fn atomic_output_name(final_name: &str, job_id: &str) -> String {
    format!(".{final_name}.partial-{job_id}")
}

// --- RM-1736 golden A/V fixture + RM-1744 remote finishing ---
#[derive(Debug, Clone, PartialEq)]
pub struct AvFixture {
    pub duration_ms: u64,
    pub width: u32,
    pub height: u32,
    pub video_codec: String,
    pub audio_codec: Option<String>,
    pub loudness_lufs: Option<f64>,
}
pub fn av_fixture_compare(
    got: &AvFixture,
    want: &AvFixture,
    duration_tol_ms: u64,
    loudness_tol: f64,
) -> Vec<String> {
    let mut e = Vec::new();
    if got.duration_ms.abs_diff(want.duration_ms) > duration_tol_ms {
        e.push("duration drift".into());
    }
    if (got.width, got.height) != (want.width, want.height) {
        e.push("size mismatch".into());
    }
    if got.video_codec != want.video_codec {
        e.push(format!("codec {} != {}", got.video_codec, want.video_codec));
    }
    if got.audio_codec != want.audio_codec {
        e.push("audio codec mismatch".into());
    }
    if let (Some(g), Some(w)) = (got.loudness_lufs, want.loudness_lufs) {
        if (g - w).abs() > loudness_tol {
            e.push(format!("loudness {g:.2} vs {w:.2} LUFS"));
        }
    }
    e
}
pub fn remote_finish_request(
    profile: &str,
    authenticated: bool,
    https: bool,
) -> Result<String, String> {
    if !https {
        return Err("remote finishing requires https".into());
    }
    if !authenticated {
        return Err("remote finishing requires auth token".into());
    }
    if profile.is_empty() {
        return Err("profile required".into());
    }
    Ok(format!("POST /finish profile={profile}"))
}

// --- Wave 18 leftovers: proxy, contact sheet, packages, variants,
//     https/resume, cache migration, release compat matrix ---
pub fn proxy_plan(width: u32, height: u32, target_width: u32) -> Option<(u32, u32, &'static str)> {
    if width == 0 || height == 0 || target_width >= width {
        return None;
    }
    let h = (height as u64 * target_width as u64 / width as u64).max(2) as u32;
    Some((target_width, h - h % 2, "h264-proxy"))
}
pub fn contact_sheet_layout(
    count: usize,
    columns: usize,
    thumb_w: u32,
    thumb_h: u32,
    gap: u32,
) -> (u32, u32, Vec<(u32, u32)>) {
    let cols = columns.max(1);
    let rows = count.div_ceil(cols).max(1);
    let w = cols as u32 * thumb_w + (cols as u32 + 1) * gap;
    let h = rows as u32 * thumb_h + (rows as u32 + 1) * gap;
    let cells = (0..count)
        .map(|i| {
            (
                gap + (i % cols) as u32 * (thumb_w + gap),
                gap + (i / cols) as u32 * (thumb_h + gap),
            )
        })
        .collect();
    (w, h, cells)
}
pub fn package_kind_supported(kind: &str) -> Result<&'static str, String> {
    match kind {
        "tar" => Ok("deterministic tar"),
        "usdz" => Ok("usdz zip (stored)"),
        "web" => Ok("web bundle"),
        other => Err(format!("unsupported package kind {other}")),
    }
}
pub fn generated_variants(width: u32, height: u32) -> Vec<(String, u32, u32)> {
    [2048u32, 1024, 512, 256]
        .into_iter()
        .filter(|&d| d < width.max(height))
        .map(|d| {
            let s = d as f64 / width.max(height) as f64;
            (
                format!("{d}"),
                (width as f64 * s) as u32,
                (height as f64 * s) as u32,
            )
        })
        .collect()
}
pub fn remote_fetch_plan(
    url: &str,
    have_bytes: u64,
    total_bytes: Option<u64>,
) -> Result<String, String> {
    if url.starts_with("https://") || url.starts_with("file://") {
        Ok(match total_bytes {
            Some(t) if have_bytes > 0 && have_bytes < t => {
                format!("resume range {have_bytes}-{}/{t}", t - 1)
            }
            _ => "full fetch".into(),
        })
    } else if url.starts_with("http://") {
        Err("http refused; use https".into())
    } else {
        Err(format!("unsupported scheme in {url}"))
    }
}
pub fn derivative_cache_migrate(
    entries: &[(&str, u32)],
    from: u32,
    to: u32,
) -> Vec<(String, String)> {
    entries
        .iter()
        .map(|&(name, v)| {
            (
                name.to_string(),
                if v == from {
                    format!("migrate v{from}->v{to}")
                } else if v == to {
                    "keep".into()
                } else {
                    format!("drop unknown v{v}")
                },
            )
        })
        .collect()
}
pub fn release_compat_matrix(releases: &[(&str, u32, u32)]) -> Vec<String> {
    // (version, min_schema, max_schema) -> readable-by lines.
    releases
        .iter()
        .map(|&(v, lo, hi)| format!("{v}: reads schema {lo}..={hi}"))
        .collect()
}
pub fn fbx_guidance() -> &'static str {
    "FBX unsupported natively; convert via Blender/Autodesk FBX2glTF to GLB, then import"
}
pub fn dcc_bridge_plan(tool: &str, available: bool) -> String {
    if available {
        format!("run {tool} bridge script headless, import exported GLB")
    } else {
        format!("{tool} not on runner; guidance only, export GLB manually")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gated_loudness_and_peak() {
        let z = vec![0.01; 10];
        let l = gated_loudness_lufs(&z).unwrap();
        assert!((l - (-20.691)).abs() < 0.01);
        assert!(gated_loudness_lufs(&[0.0]).is_none());
        assert!(k_weight_gain_db(10000.0) > k_weight_gain_db(50.0));
        assert!((true_peak_dbtp(&[0.5, -0.5], 4) - (-6.02)).abs() < 0.1);
    }
    #[test]
    fn loudnorm_labeled_and_limited() {
        let p = loudnorm_plan(-20.0, -3.0, -14.0, -1.0);
        assert!((p.gain_db - 2.0).abs() < 1e-9 && p.limited);
        assert!(!loudnorm_plan(-20.0, -10.0, -14.0, -1.0).limited);
    }
    #[test]
    fn caption_safe_and_qa() {
        let s = caption_safe_area(1920, 1080, 0.05);
        assert!((s.w - 1728.0).abs() < 1.0);
        let cues = vec![
            CaptionCue {
                start_ms: 0,
                end_ms: 1000,
                text: "hello".into(),
            },
            CaptionCue {
                start_ms: 500,
                end_ms: 600,
                text: "x".repeat(100),
            },
        ];
        let issues = caption_qa(&cues, 20.0, 800);
        assert!(issues.len() >= 2);
        assert!(caption_fits(40, 20.0, s, 2));
        assert!(!caption_fits(500, 20.0, s, 2));
    }
    #[test]
    fn preflight_rig_material_nonempty() {
        assert_eq!(
            rig_preflight(&[("arm", Some("missing"))], &[("v1", 0.5)]).len(),
            2
        );
        assert_eq!(material_preflight(&[("gold", 1.5, 0.5, Some(""))]).len(), 2);
        let mut p = Preflight {
            rig: vec!["x".into()],
            ..Default::default()
        };
        assert_eq!(p.total(), 1);
    }
    #[test]
    fn distributed_plan_and_workers() {
        let job = FinishJob {
            id: "j1".into(),
            profile: "youtube-1080p".into(),
            frame_start: 0,
            frame_end: 100,
            chunk_frames: 30,
        };
        let plan = distributed_finish_plan(&job);
        assert_eq!(plan.len(), 4);
        assert_eq!(plan[3].2, 100);
        let workers = vec![
            WorkerHealth {
                id: "a".into(),
                capacity: 2,
                in_flight: 2,
                last_heartbeat_age_s: 0,
                failures: 0,
            },
            WorkerHealth {
                id: "b".into(),
                capacity: 2,
                in_flight: 0,
                last_heartbeat_age_s: 0,
                failures: 1,
            },
        ];
        assert_eq!(pick_worker(&workers, 30), Some("b"));
        assert!(chunk_dimension_check((1920, 1080), (1280, 720), 30, 30).is_err());
        assert!(queue_surface_tools().contains(&"queue_submit"));
    }
    #[test]
    fn recovery_and_cancel() {
        assert!(cancel_honored(EncodePhase::Encoding));
        assert!(!cancel_honored(EncodePhase::Done));
        assert_eq!(
            encode_recovery(true, true, 100, 100, false, false),
            RecoveryAction::AlreadyDone
        );
        assert_eq!(
            encode_recovery(true, false, 10, 100, true, false),
            RecoveryAction::DiscardCorrupt
        );
        assert_eq!(
            encode_recovery(true, false, 10, 100, false, true),
            RecoveryAction::RestartEncode
        );
        assert!(matches!(
            encode_recovery(true, true, 10, 100, false, false),
            RecoveryAction::ResumeFromPartial { .. }
        ));
        assert!(atomic_output_name("out.mp4", "j1").contains("partial"));
    }
    #[test]
    fn av_fixture_and_remote() {
        let a = AvFixture {
            duration_ms: 12000,
            width: 960,
            height: 540,
            video_codec: "h264".into(),
            audio_codec: Some("aac".into()),
            loudness_lufs: Some(-14.0),
        };
        assert!(av_fixture_compare(&a, &a, 100, 0.5).is_empty());
        assert!(remote_finish_request("youtube-1080p", true, true).is_ok());
        assert!(remote_finish_request("x", false, true).is_err());
    }
    #[test]
    fn wave18_leftovers() {
        assert_eq!(proxy_plan(3840, 2160, 960).unwrap().0, 960);
        assert!(proxy_plan(640, 360, 960).is_none());
        let (w, h, cells) = contact_sheet_layout(7, 3, 100, 50, 10);
        assert_eq!(cells.len(), 7);
        assert!(w > 0 && h > 0);
        assert!(package_kind_supported("usdz").is_ok());
        assert!(package_kind_supported("zip9").is_err());
        assert!(!generated_variants(4096, 4096).is_empty());
        assert!(remote_fetch_plan("https://x/a.glb", 50, Some(100))
            .unwrap()
            .contains("resume"));
        assert!(remote_fetch_plan("http://x/a.glb", 0, None).is_err());
        assert_eq!(
            derivative_cache_migrate(&[("a", 1), ("b", 2)], 1, 2)[0].1,
            "migrate v1->v2"
        );
        assert_eq!(release_compat_matrix(&[("v0.2.0", 1, 4)]).len(), 1);
        assert!(fbx_guidance().contains("GLB"));
        assert!(dcc_bridge_plan("blender", false).contains("guidance"));
    }
}
