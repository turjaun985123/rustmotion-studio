//! Phase F writer 3: Rust mirror of D06/D17/D30 surface
//! wiring (`editor/src/evidence2EfSurface.ts`). Decides
//! mount/readonly/blocked, RTL mirroring and fallback text
//! per workstream + environment; never drops a surface
//! silently. New file only: integrator adds `pub mod`.

use crate::evidence2_ef_catalog::row_for;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Host {
    Tauri,
    Browser,
    Embed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mount {
    Panel,
    Readonly,
    Blocked,
}

#[derive(Debug, Clone, Copy)]
pub struct Env<'a> {
    pub host: Host,
    pub lang: &'a str,
    pub reduced_motion: bool,
    pub session: bool,
    /// "webgpu" | "webgl2" | "canvas2d" | "none"
    pub tier: &'a str,
    pub xr_supported: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub ws: String,
    pub mount: Mount,
    pub panel: &'static str,
    /// D10 stable code, None for a full panel.
    pub code: Option<&'static str>,
    pub role: &'static str,
    pub dir: &'static str,
    pub rtl_mirrored: bool,
    pub motion_ms: u32,
    pub fallback: String,
}

/// D17: RTL languages (mirrors editor packAccess rules).
pub fn direction_for_lang(lang: &str) -> &'static str {
    let base = lang.to_ascii_lowercase();
    let base = base.split('-').next().unwrap_or("en");
    match base {
        "ar" | "he" | "fa" | "ur" | "ps" | "yi" | "dv" | "ckb" => "rtl",
        _ => "ltr",
    }
}

pub fn resolve_surface(ws: &str, env: &Env<'_>) -> Plan {
    let dir = direction_for_lang(env.lang);
    let Some(row) = row_for(ws) else {
        return Plan {
            ws: ws.to_string(),
            mount: Mount::Blocked,
            panel: "",
            code: Some("EF2_UNKNOWN_WORKSTREAM"),
            role: "alert",
            dir,
            rtl_mirrored: dir == "rtl",
            motion_ms: 0,
            fallback: "Use E01..E20 or F01..F20".to_string(),
        };
    };
    let (mount, code) = if row.id == "F16" && env.host != Host::Tauri && !env.xr_supported {
        (Mount::Blocked, Some("EF2_XR_UNSUPPORTED"))
    } else if env.host == Host::Embed && row.editable {
        (Mount::Readonly, Some("EF2_EMBED_READONLY"))
    } else if env.host == Host::Browser && row.editable && !env.session {
        (Mount::Readonly, Some("EF2_NO_SESSION"))
    } else if env.host != Host::Tauri && env.tier == "none" {
        (Mount::Blocked, Some("EF2_TIER_TOO_LOW"))
    } else if env.host != Host::Tauri && env.tier == "canvas2d" && row.id.starts_with('F') {
        (Mount::Readonly, Some("EF2_TIER_TOO_LOW"))
    } else {
        (Mount::Panel, None)
    };
    Plan {
        ws: row.id.to_string(),
        mount,
        panel: row.panel,
        code,
        role: row.role,
        dir,
        rtl_mirrored: dir == "rtl",
        motion_ms: if env.reduced_motion { 0 } else { 160 },
        fallback: if mount == Mount::Panel {
            String::new()
        } else {
            row.web_fallback.to_string()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(host: Host) -> Env<'static> {
        Env {
            host,
            lang: "en",
            reduced_motion: false,
            session: false,
            tier: "webgl2",
            xr_supported: false,
        }
    }

    #[test]
    fn tauri_panels_browser_readonly_embed_readonly() {
        assert_eq!(
            resolve_surface("E03", &env(Host::Tauri)).mount,
            Mount::Panel
        );
        let p = resolve_surface("E03", &env(Host::Browser));
        assert_eq!((p.mount, p.code), (Mount::Readonly, Some("EF2_NO_SESSION")));
        assert!(!p.fallback.is_empty());
        let mut e = env(Host::Embed);
        e.session = true;
        assert_eq!(resolve_surface("F06", &e).code, Some("EF2_EMBED_READONLY"));
    }

    #[test]
    fn xr_and_tier_gates() {
        assert_eq!(
            resolve_surface("F16", &env(Host::Browser)).mount,
            Mount::Blocked
        );
        let mut e = env(Host::Browser);
        e.xr_supported = true;
        assert_eq!(resolve_surface("F16", &e).mount, Mount::Panel);
        e.tier = "canvas2d";
        assert_eq!(resolve_surface("F02", &e).code, Some("EF2_TIER_TOO_LOW"));
        e.tier = "none";
        assert_eq!(resolve_surface("F02", &e).mount, Mount::Blocked);
    }

    #[test]
    fn rtl_bn_and_unknown() {
        let mut e = env(Host::Tauri);
        e.lang = "ar-EG";
        let p = resolve_surface("E14", &e);
        assert_eq!((p.dir, p.rtl_mirrored), ("rtl", true));
        e.lang = "bn";
        assert_eq!(resolve_surface("E04", &e).dir, "ltr");
        e.reduced_motion = true;
        assert_eq!(resolve_surface("E04", &e).motion_ms, 0);
        assert_eq!(
            resolve_surface("Z99", &e).code,
            Some("EF2_UNKNOWN_WORKSTREAM")
        );
    }
}
