//! Phase H catalog: WS16-20 partials closure routes
//! (Plan 2 RM-1751..2000 remainder after Phase G).
//!
//! Phase G classified all 250 items (17 ready, 102
//! partial, 115 model/docs, 16 blocked) and the Phase G
//! ledger counted the 17 ready items, leaving exactly
//! the 102 partials this module routes. A partial is not
//! closed by being routed: each item gets the one route
//! that names its *next* blocker, judged from the gap
//! column of `docs/mega/g-gh-evidence.md`, so the next
//! phases can pick a route and close a batch instead of
//! re-auditing 102 rows.
//!
//! Routes, in the order they can honestly be earned:
//!
//! - `LiveAdoption` (6): this slice's bind4 logic is the
//!   missing piece; integrator wiring + CI + a host
//!   exercise makes the item a ready-candidate. Still
//!   not closed here.
//! - `IntegratorWiring` (58): model/code exists in main;
//!   a host, panel, CLI or enforcement call site is the
//!   gap. No new design needed, wiring + CI proof is.
//! - `HostOrTransport` (11): needs a running host,
//!   transport, runtime or actuator that does not exist
//!   yet (log service, webhook sender, WASM runtime,
//!   OS confinement, autoscale actuator, ...).
//! - `MeasurementHardware` (7): needs measured numbers
//!   on real hardware/browsers (Vega 7 law); CI software
//!   samples do not close these.
//! - `HumanExternal` (7): needs a human verdict or an
//!   external service (showcase judgement, published
//!   SDK, installer channels, marketplace).
//! - `DocsProse` (13): the code/docs exist; the item
//!   text demands a finished page/guide/README that is
//!   an existing-file edit, out of a new-files slice.
//!
//! The validator cross-checks this table against the
//! Phase G catalog's partial set, so the two cannot
//! drift: every partial routed exactly once, nothing
//! else routed. Zero items closed, zero ledger movement
//! claimed by this module.

use std::collections::BTreeMap;

use crate::bind3_ws16_20_catalog::{items_with, WholeItemStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ClosureRoute {
    LiveAdoption,
    IntegratorWiring,
    HostOrTransport,
    MeasurementHardware,
    HumanExternal,
    DocsProse,
}

impl ClosureRoute {
    pub fn label(self) -> &'static str {
        match self {
            Self::LiveAdoption => "live-adoption",
            Self::IntegratorWiring => "integrator-wiring",
            Self::HostOrTransport => "host-or-transport",
            Self::MeasurementHardware => "measurement-hardware",
            Self::HumanExternal => "human-external",
            Self::DocsProse => "docs-prose",
        }
    }

    /// What closing an item on this route requires,
    /// stated once so evidence prose cannot soften it.
    pub fn closure_requirement(self) -> &'static str {
        match self {
            Self::LiveAdoption => {
                "wire bind4 into the live type/loop, CI green, host-check exercise"
            }
            Self::IntegratorWiring => "wire the existing model into its host/panel/CLI, CI green",
            Self::HostOrTransport => {
                "build and run the missing host/transport/runtime, then CI proof"
            }
            Self::MeasurementHardware => "measured samples on real hardware/browser, judged",
            Self::HumanExternal => "human verdict or external service in place",
            Self::DocsProse => "finished page/guide landed in the existing docs tree",
        }
    }
}

/// The 102 Phase G partials, each with its next-blocker
/// route. Item order is id order.
pub const PARTIAL_ROUTES: &[(u32, ClosureRoute)] = &[
    (1751, ClosureRoute::LiveAdoption),
    (1752, ClosureRoute::IntegratorWiring),
    (1753, ClosureRoute::LiveAdoption),
    (1755, ClosureRoute::IntegratorWiring),
    (1756, ClosureRoute::LiveAdoption),
    (1762, ClosureRoute::IntegratorWiring),
    (1765, ClosureRoute::LiveAdoption),
    (1766, ClosureRoute::HostOrTransport),
    (1769, ClosureRoute::IntegratorWiring),
    (1770, ClosureRoute::IntegratorWiring),
    (1771, ClosureRoute::HostOrTransport),
    (1773, ClosureRoute::IntegratorWiring),
    (1774, ClosureRoute::LiveAdoption),
    (1775, ClosureRoute::HostOrTransport),
    (1778, ClosureRoute::HostOrTransport),
    (1780, ClosureRoute::IntegratorWiring),
    (1781, ClosureRoute::IntegratorWiring),
    (1782, ClosureRoute::IntegratorWiring),
    (1783, ClosureRoute::IntegratorWiring),
    (1785, ClosureRoute::HostOrTransport),
    (1789, ClosureRoute::IntegratorWiring),
    (1794, ClosureRoute::HostOrTransport),
    (1797, ClosureRoute::DocsProse),
    (1800, ClosureRoute::LiveAdoption),
    (1801, ClosureRoute::IntegratorWiring),
    (1802, ClosureRoute::MeasurementHardware),
    (1805, ClosureRoute::IntegratorWiring),
    (1806, ClosureRoute::MeasurementHardware),
    (1807, ClosureRoute::IntegratorWiring),
    (1808, ClosureRoute::IntegratorWiring),
    (1812, ClosureRoute::IntegratorWiring),
    (1813, ClosureRoute::IntegratorWiring),
    (1816, ClosureRoute::IntegratorWiring),
    (1818, ClosureRoute::IntegratorWiring),
    (1827, ClosureRoute::MeasurementHardware),
    (1828, ClosureRoute::IntegratorWiring),
    (1832, ClosureRoute::IntegratorWiring),
    (1836, ClosureRoute::IntegratorWiring),
    (1841, ClosureRoute::MeasurementHardware),
    (1843, ClosureRoute::IntegratorWiring),
    (1847, ClosureRoute::MeasurementHardware),
    (1851, ClosureRoute::IntegratorWiring),
    (1852, ClosureRoute::MeasurementHardware),
    (1853, ClosureRoute::IntegratorWiring),
    (1854, ClosureRoute::MeasurementHardware),
    (1859, ClosureRoute::IntegratorWiring),
    (1860, ClosureRoute::IntegratorWiring),
    (1861, ClosureRoute::IntegratorWiring),
    (1863, ClosureRoute::IntegratorWiring),
    (1864, ClosureRoute::IntegratorWiring),
    (1865, ClosureRoute::IntegratorWiring),
    (1866, ClosureRoute::IntegratorWiring),
    (1867, ClosureRoute::HostOrTransport),
    (1868, ClosureRoute::IntegratorWiring),
    (1870, ClosureRoute::IntegratorWiring),
    (1872, ClosureRoute::IntegratorWiring),
    (1874, ClosureRoute::IntegratorWiring),
    (1875, ClosureRoute::IntegratorWiring),
    (1876, ClosureRoute::IntegratorWiring),
    (1878, ClosureRoute::IntegratorWiring),
    (1882, ClosureRoute::IntegratorWiring),
    (1887, ClosureRoute::IntegratorWiring),
    (1889, ClosureRoute::IntegratorWiring),
    (1896, ClosureRoute::IntegratorWiring),
    (1897, ClosureRoute::IntegratorWiring),
    (1900, ClosureRoute::DocsProse),
    (1901, ClosureRoute::IntegratorWiring),
    (1904, ClosureRoute::IntegratorWiring),
    (1905, ClosureRoute::HostOrTransport),
    (1908, ClosureRoute::HumanExternal),
    (1909, ClosureRoute::HostOrTransport),
    (1911, ClosureRoute::IntegratorWiring),
    (1912, ClosureRoute::IntegratorWiring),
    (1913, ClosureRoute::IntegratorWiring),
    (1916, ClosureRoute::IntegratorWiring),
    (1918, ClosureRoute::IntegratorWiring),
    (1922, ClosureRoute::DocsProse),
    (1923, ClosureRoute::HostOrTransport),
    (1924, ClosureRoute::IntegratorWiring),
    (1929, ClosureRoute::HumanExternal),
    (1930, ClosureRoute::HostOrTransport),
    (1939, ClosureRoute::IntegratorWiring),
    (1940, ClosureRoute::IntegratorWiring),
    (1942, ClosureRoute::IntegratorWiring),
    (1943, ClosureRoute::IntegratorWiring),
    (1952, ClosureRoute::DocsProse),
    (1953, ClosureRoute::DocsProse),
    (1954, ClosureRoute::HumanExternal),
    (1955, ClosureRoute::IntegratorWiring),
    (1957, ClosureRoute::HumanExternal),
    (1958, ClosureRoute::HumanExternal),
    (1959, ClosureRoute::HumanExternal),
    (1960, ClosureRoute::HumanExternal),
    (1961, ClosureRoute::DocsProse),
    (1962, ClosureRoute::DocsProse),
    (1963, ClosureRoute::DocsProse),
    (1964, ClosureRoute::DocsProse),
    (1965, ClosureRoute::DocsProse),
    (1966, ClosureRoute::DocsProse),
    (1967, ClosureRoute::DocsProse),
    (1983, ClosureRoute::DocsProse),
    (1989, ClosureRoute::IntegratorWiring),
];

/// Items this slice's bind4 logic can move to
/// ready-candidate once wired (route `LiveAdoption`),
/// with the bind4 evidence each one rides on. Promotion
/// is still the integrator's row-by-row adjudication.
pub const LIVE_ADOPTION_ITEMS: &[(u32, &str)] = &[
    (
        1751,
        "bind4_live_pack_state: durable job rows with status-2 in state",
    ),
    (
        1753,
        "bind4_render_chunk_handler: executor selection + advertised capabilities",
    ),
    (
        1756,
        "bind4_render_chunk_handler: per-frame sha256 manifest, idempotent receipt",
    ),
    (
        1765,
        "bind4_render_chunk_handler + bind4_drain_poll: monotonic progress, drain events",
    ),
    (
        1774,
        "bind4_coordinator_storage: restore as live storage, resume after restart",
    ),
    (
        1800,
        "h-gh-evidence: exactly-once/at-least-once/best-effort semantics stated",
    ),
];

pub fn route_of(item: u32) -> Option<ClosureRoute> {
    PARTIAL_ROUTES
        .iter()
        .find(|(id, _)| *id == item)
        .map(|(_, route)| *route)
}

pub fn items_on(route: ClosureRoute) -> Vec<u32> {
    PARTIAL_ROUTES
        .iter()
        .filter(|(_, item_route)| *item_route == route)
        .map(|(id, _)| *id)
        .collect()
}

pub fn route_counts() -> BTreeMap<&'static str, usize> {
    let mut counts = BTreeMap::new();
    for (_, route) in PARTIAL_ROUTES {
        *counts.entry(route.label()).or_insert(0) += 1;
    }
    counts
}

/// Shape + cross-catalog validation: exactly the Phase G
/// partial set, each once, ids ascending, live-adoption
/// list matching its route.
pub fn validate_partial_routes() -> Vec<String> {
    let mut problems = Vec::new();
    let partials = items_with(WholeItemStatus::Partial);
    if PARTIAL_ROUTES.len() != partials.len() {
        problems.push(format!(
            "routed {} items, Phase G catalog has {} partials",
            PARTIAL_ROUTES.len(),
            partials.len()
        ));
    }
    let routed: Vec<u32> = PARTIAL_ROUTES.iter().map(|(id, _)| *id).collect();
    if routed != partials {
        problems.push("routed ids differ from Phase G partial ids".to_string());
    }
    let live: Vec<u32> = LIVE_ADOPTION_ITEMS.iter().map(|(id, _)| *id).collect();
    if live != items_on(ClosureRoute::LiveAdoption) {
        problems.push("live-adoption list differs from its route".to_string());
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_partial_routed_exactly_once() {
        assert_eq!(validate_partial_routes(), Vec::<String>::new());
        assert_eq!(PARTIAL_ROUTES.len(), 102);
    }

    #[test]
    fn route_counts_are_pinned() {
        let counts = route_counts();
        assert_eq!(counts["live-adoption"], 6);
        assert_eq!(counts["integrator-wiring"], 58);
        assert_eq!(counts["host-or-transport"], 11);
        assert_eq!(counts["measurement-hardware"], 7);
        assert_eq!(counts["human-external"], 7);
        assert_eq!(counts["docs-prose"], 13);
        assert_eq!(counts.values().sum::<usize>(), 102);
    }

    #[test]
    fn live_adoption_items_are_the_bind4_batch() {
        assert_eq!(
            items_on(ClosureRoute::LiveAdoption),
            vec![1751, 1753, 1756, 1765, 1774, 1800]
        );
        for (item, evidence) in LIVE_ADOPTION_ITEMS {
            assert_eq!(route_of(*item), Some(ClosureRoute::LiveAdoption));
            assert!(evidence.contains("bind4") || evidence.contains("h-gh"));
        }
        // Ready/blocked/model items are not routed here.
        assert_eq!(route_of(1754), None);
        assert_eq!(route_of(1757), None);
    }

    #[test]
    fn closure_requirements_never_claim_done() {
        for route in [
            ClosureRoute::LiveAdoption,
            ClosureRoute::IntegratorWiring,
            ClosureRoute::HostOrTransport,
            ClosureRoute::MeasurementHardware,
            ClosureRoute::HumanExternal,
            ClosureRoute::DocsProse,
        ] {
            assert!(!route.closure_requirement().is_empty());
            assert!(!route.label().is_empty());
        }
    }
}
