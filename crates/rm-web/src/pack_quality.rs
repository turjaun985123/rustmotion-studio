//! Mega pack (Plan 3 domain F): adaptive quality controller and
//! offline/PWA model. Pure logic with injected frame times and
//! clock; no DOM, no service-worker registration. Covers F10
//! mobile performance/thermal, F02/F03 tier quality, F08/F20
//! offline caching and PWA install/update lifecycle.

use crate::pack_capability::QualityTier;

/// Frame-time driven adaptive quality (F10/D12/D34/D35).
/// Downgrades fast (sustained slow frames), upgrades slowly
/// (long calm window + cooldown) to avoid oscillation.
#[derive(Debug, Clone)]
pub struct AdaptiveQuality {
    pub current: QualityTier,
    pub target_frame_ms: f32,
    ema_frame_ms: f32,
    slow_streak: u32,
    calm_streak: u32,
    frames_since_change: u32,
    pub changes: u32,
    pub locked: bool, // user picked a fixed quality
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityChange {
    None,
    Downgraded(QualityTier),
    Upgraded(QualityTier),
}

impl AdaptiveQuality {
    pub fn new(start: QualityTier, target_fps: u32) -> AdaptiveQuality {
        AdaptiveQuality {
            current: start,
            target_frame_ms: 1000.0 / target_fps.max(1) as f32,
            ema_frame_ms: 1000.0 / target_fps.max(1) as f32,
            slow_streak: 0,
            calm_streak: 0,
            frames_since_change: 0,
            changes: 0,
            locked: false,
        }
    }
    pub fn ema_frame_ms(&self) -> f32 {
        self.ema_frame_ms
    }
    /// Feed one rendered frame's duration; returns any change.
    pub fn on_frame(&mut self, frame_ms: f32) -> QualityChange {
        let frame_ms = frame_ms.clamp(0.1, 1000.0);
        self.ema_frame_ms = self.ema_frame_ms * 0.9 + frame_ms * 0.1;
        self.frames_since_change += 1;
        if self.locked {
            return QualityChange::None;
        }
        if self.ema_frame_ms > self.target_frame_ms * 1.25 {
            self.slow_streak += 1;
            self.calm_streak = 0;
        } else if self.ema_frame_ms < self.target_frame_ms * 0.6 {
            self.calm_streak += 1;
            self.slow_streak = 0;
        } else {
            self.slow_streak = 0;
            self.calm_streak = 0;
        }
        // Downgrade after ~0.5 s of sustained slowness.
        if self.slow_streak >= 30 && self.current != QualityTier::Low {
            self.current = self.current.step_down();
            self.slow_streak = 0;
            self.frames_since_change = 0;
            self.changes += 1;
            return QualityChange::Downgraded(self.current);
        }
        // Upgrade only after ~10 s calm and 5 s since last change.
        if self.calm_streak >= 600
            && self.frames_since_change >= 300
            && self.current != QualityTier::Ultra
        {
            self.current = self.current.step_up();
            self.calm_streak = 0;
            self.frames_since_change = 0;
            self.changes += 1;
            return QualityChange::Upgraded(self.current);
        }
        QualityChange::None
    }
    /// Thermal/battery pressure forces an immediate ceiling
    /// (F10): serious/critical thermal state caps at Low/Medium
    /// regardless of frame times.
    pub fn apply_thermal_ceiling(&mut self, thermal: ThermalState) -> QualityChange {
        let ceiling = match thermal {
            ThermalState::Nominal | ThermalState::Fair => return QualityChange::None,
            ThermalState::Serious => QualityTier::Medium,
            ThermalState::Critical => QualityTier::Low,
        };
        if self.current > ceiling {
            self.current = ceiling;
            self.changes += 1;
            self.frames_since_change = 0;
            QualityChange::Downgraded(ceiling)
        } else {
            QualityChange::None
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThermalState {
    Nominal,
    Fair,
    Serious,
    Critical,
}

/// Battery-aware ceiling: low battery + not charging caps quality.
pub fn battery_ceiling(level_fraction: f32, charging: bool) -> Option<QualityTier> {
    if charging {
        return None;
    }
    if level_fraction <= 0.1 {
        Some(QualityTier::Low)
    } else if level_fraction <= 0.25 {
        Some(QualityTier::Medium)
    } else {
        None
    }
}

/// Network-aware start quality (F07/F10): save-data or 2G/3G
/// starts low; the controller may upgrade later.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectiveConnection {
    Slow2g,
    G2,
    G3,
    G4,
    Unknown,
}

pub fn network_start_quality(conn: EffectiveConnection, save_data: bool) -> QualityTier {
    if save_data {
        return QualityTier::Low;
    }
    match conn {
        EffectiveConnection::Slow2g | EffectiveConnection::G2 => QualityTier::Low,
        EffectiveConnection::G3 => QualityTier::Medium,
        EffectiveConnection::G4 | EffectiveConnection::Unknown => QualityTier::High,
    }
}

/// Combined ceiling = min of thermal/battery/network ceilings.
pub fn quality_ceiling(
    thermal: ThermalState,
    battery: Option<QualityTier>,
    network: QualityTier,
) -> QualityTier {
    let thermal_cap = match thermal {
        ThermalState::Nominal | ThermalState::Fair => QualityTier::Ultra,
        ThermalState::Serious => QualityTier::Medium,
        ThermalState::Critical => QualityTier::Low,
    };
    let mut cap = thermal_cap.min(network);
    if let Some(b) = battery {
        cap = cap.min(b);
    }
    cap
}

// ---- Offline / PWA model (F08/F20) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheStrategy {
    CacheFirst,
    NetworkFirst,
    StaleWhileRevalidate,
    NetworkOnly,
    CacheOnly,
}

/// Strategy per request class: app shell cache-first, scene
/// manifests stale-while-revalidate, API/auth network-only,
/// media cache-first with range support handled by host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestClass {
    AppShell,
    WasmCore,
    SceneManifest,
    Asset,
    Api,
    Auth,
    Telemetry,
}

pub fn strategy_for(class: RequestClass) -> CacheStrategy {
    match class {
        RequestClass::AppShell | RequestClass::WasmCore | RequestClass::Asset => {
            CacheStrategy::CacheFirst
        }
        RequestClass::SceneManifest => CacheStrategy::StaleWhileRevalidate,
        RequestClass::Api => CacheStrategy::NetworkFirst,
        RequestClass::Auth | RequestClass::Telemetry => CacheStrategy::NetworkOnly,
    }
}

/// Service-worker update lifecycle model (F20/D18/D20): a new
/// worker waits until old clients close or the user accepts;
/// never swap the WASM core mid-session silently.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwState {
    None,
    Installing,
    Waiting,
    Active,
    Redundant,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwLifecycle {
    pub state: SwState,
    pub active_version: u32,
    pub waiting_version: Option<u32>,
    pub clients_open: u32,
}

impl SwLifecycle {
    pub fn new(active_version: u32) -> SwLifecycle {
        SwLifecycle {
            state: if active_version > 0 {
                SwState::Active
            } else {
                SwState::None
            },
            active_version,
            waiting_version: None,
            clients_open: 1,
        }
    }
    pub fn update_found(&mut self, version: u32) -> Result<(), &'static str> {
        if version <= self.active_version {
            return Err("SW_VERSION_NOT_NEWER");
        }
        self.state = SwState::Waiting;
        self.waiting_version = Some(version);
        Ok(())
    }
    /// Activate the waiting worker: allowed when no clients are
    /// open, or the user explicitly accepted the update.
    pub fn activate(&mut self, user_accepted: bool) -> Result<u32, &'static str> {
        let version = self.waiting_version.ok_or("SW_NOTHING_WAITING")?;
        if self.clients_open > 0 && !user_accepted {
            return Err("SW_CLIENTS_OPEN");
        }
        self.active_version = version;
        self.waiting_version = None;
        self.state = SwState::Active;
        Ok(version)
    }
    pub fn client_closed(&mut self) {
        self.clients_open = self.clients_open.saturating_sub(1);
    }
}

/// PWA installability criteria model (F20): manifest fields,
/// icons, HTTPS, service worker. Returns missing criteria.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PwaCriteria {
    pub https: bool,
    pub has_manifest: bool,
    pub has_name: bool,
    pub has_start_url: bool,
    pub has_display_standalone: bool,
    pub has_icon_192: bool,
    pub has_icon_512: bool,
    pub has_service_worker: bool,
}

pub fn pwa_missing(c: &PwaCriteria) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if !c.https {
        missing.push("https");
    }
    if !c.has_manifest {
        missing.push("manifest");
    }
    if !c.has_name {
        missing.push("name");
    }
    if !c.has_start_url {
        missing.push("start_url");
    }
    if !c.has_display_standalone {
        missing.push("display");
    }
    if !c.has_icon_192 {
        missing.push("icon_192");
    }
    if !c.has_icon_512 {
        missing.push("icon_512");
    }
    if !c.has_service_worker {
        missing.push("service_worker");
    }
    missing
}

pub fn pwa_installable(c: &PwaCriteria) -> bool {
    pwa_missing(c).is_empty()
}

/// Offline readiness: which required assets are missing from
/// cache, so the UI can say "download for offline" honestly.
pub fn offline_missing<'a>(required: &[&'a str], cached: &[&str]) -> Vec<&'a str> {
    required
        .iter()
        .copied()
        .filter(|r| !cached.contains(r))
        .collect()
}

/// Precache plan: app shell + wasm first, then required scene
/// assets, bounded by a byte budget (D13/D37).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrecacheItem {
    pub path: String,
    pub bytes: u64,
    pub essential: bool,
}

pub fn precache_plan(items: &[PrecacheItem], budget_bytes: u64) -> Vec<&PrecacheItem> {
    let mut ordered: Vec<&PrecacheItem> = items.iter().collect();
    ordered.sort_by(|a, b| b.essential.cmp(&a.essential).then(a.bytes.cmp(&b.bytes)));
    let mut used = 0u64;
    let mut plan = Vec::new();
    for item in ordered {
        if item.essential || used + item.bytes <= budget_bytes {
            used += item.bytes;
            plan.push(item);
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adaptive_downgrades_on_sustained_slow_frames() {
        let mut q = AdaptiveQuality::new(QualityTier::High, 60);
        let mut change = QualityChange::None;
        for _ in 0..200 {
            change = q.on_frame(40.0);
            if change != QualityChange::None {
                break;
            }
        }
        assert_eq!(change, QualityChange::Downgraded(QualityTier::Medium));
        assert_eq!(q.changes, 1);
    }

    #[test]
    fn adaptive_no_change_at_target_and_locked() {
        let mut q = AdaptiveQuality::new(QualityTier::High, 60);
        for _ in 0..120 {
            assert_eq!(q.on_frame(16.7), QualityChange::None);
        }
        q.locked = true;
        for _ in 0..200 {
            assert_eq!(q.on_frame(100.0), QualityChange::None);
        }
        assert_eq!(q.current, QualityTier::High);
    }

    #[test]
    fn adaptive_upgrade_is_slow() {
        let mut q = AdaptiveQuality::new(QualityTier::Low, 60);
        let mut upgraded_at = None;
        for frame in 0..2000 {
            if let QualityChange::Upgraded(t) = q.on_frame(4.0) {
                assert_eq!(t, QualityTier::Medium);
                upgraded_at = Some(frame);
                break;
            }
        }
        let at = upgraded_at.expect("should eventually upgrade");
        assert!(at >= 600, "upgrade too eager at frame {at}");
    }

    #[test]
    fn thermal_and_battery_ceilings() {
        let mut q = AdaptiveQuality::new(QualityTier::Ultra, 60);
        assert_eq!(
            q.apply_thermal_ceiling(ThermalState::Fair),
            QualityChange::None
        );
        assert_eq!(
            q.apply_thermal_ceiling(ThermalState::Serious),
            QualityChange::Downgraded(QualityTier::Medium)
        );
        assert_eq!(
            q.apply_thermal_ceiling(ThermalState::Critical),
            QualityChange::Downgraded(QualityTier::Low)
        );
        assert_eq!(battery_ceiling(0.05, false), Some(QualityTier::Low));
        assert_eq!(battery_ceiling(0.05, true), None);
        assert_eq!(battery_ceiling(0.9, false), None);
    }

    #[test]
    fn network_and_combined_ceiling() {
        assert_eq!(
            network_start_quality(EffectiveConnection::G4, true),
            QualityTier::Low
        );
        assert_eq!(
            network_start_quality(EffectiveConnection::G3, false),
            QualityTier::Medium
        );
        assert_eq!(
            quality_ceiling(
                ThermalState::Serious,
                Some(QualityTier::Low),
                QualityTier::High
            ),
            QualityTier::Low
        );
    }

    #[test]
    fn cache_strategies_never_cache_auth() {
        assert_eq!(strategy_for(RequestClass::Auth), CacheStrategy::NetworkOnly);
        assert_eq!(
            strategy_for(RequestClass::Telemetry),
            CacheStrategy::NetworkOnly
        );
        assert_eq!(
            strategy_for(RequestClass::WasmCore),
            CacheStrategy::CacheFirst
        );
        assert_eq!(
            strategy_for(RequestClass::SceneManifest),
            CacheStrategy::StaleWhileRevalidate
        );
    }

    #[test]
    fn sw_update_waits_for_clients_or_user() {
        let mut sw = SwLifecycle::new(1);
        assert!(sw.update_found(1).is_err());
        sw.update_found(2).unwrap();
        assert_eq!(sw.activate(false), Err("SW_CLIENTS_OPEN"));
        assert_eq!(sw.active_version, 1);
        sw.client_closed();
        assert_eq!(sw.activate(false).unwrap(), 2);
        assert_eq!(sw.activate(true), Err("SW_NOTHING_WAITING"));
        // User-accepted path with clients open.
        let mut sw2 = SwLifecycle::new(1);
        sw2.update_found(3).unwrap();
        assert_eq!(sw2.activate(true).unwrap(), 3);
    }

    #[test]
    fn pwa_criteria_and_offline_missing() {
        let full = PwaCriteria {
            https: true,
            has_manifest: true,
            has_name: true,
            has_start_url: true,
            has_display_standalone: true,
            has_icon_192: true,
            has_icon_512: true,
            has_service_worker: true,
        };
        assert!(pwa_installable(&full));
        let partial = PwaCriteria {
            https: true,
            ..Default::default()
        };
        assert_eq!(pwa_missing(&partial).len(), 7);
        assert_eq!(offline_missing(&["a", "b", "c"], &["a", "c"]), vec!["b"]);
    }

    #[test]
    fn precache_essential_first_within_budget() {
        let items = vec![
            PrecacheItem {
                path: "big.png".into(),
                bytes: 900,
                essential: false,
            },
            PrecacheItem {
                path: "core.wasm".into(),
                bytes: 500,
                essential: true,
            },
            PrecacheItem {
                path: "small.css".into(),
                bytes: 100,
                essential: false,
            },
        ];
        let plan: Vec<&str> = precache_plan(&items, 700)
            .iter()
            .map(|i| i.path.as_str())
            .collect();
        assert_eq!(plan, vec!["core.wasm", "small.css"]);
    }
}
