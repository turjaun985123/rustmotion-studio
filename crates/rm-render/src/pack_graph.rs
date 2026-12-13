//! Render-graph planning (Plan 3 C11 RM-4501..4550, backend tiers
//! C12 RM-4551..4600 / C13 RM-4601..4650, debug views C20).
//!
//! Pure planning: pass DAG validation + topological order,
//! transient resource lifetimes and aliasing slots, barrier
//! inference, capability-based tier downgrade, and debug-view
//! selection. No wgpu types. Phase A: not wired into `lib.rs`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ResourceKindPlan {
    ColorTarget,
    DepthTarget,
    StorageBuffer,
    UniformBuffer,
    Texture,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResourcePlan {
    pub name: String,
    pub kind: ResourceKindPlan,
    pub width: u32,
    pub height: u32,
    pub bytes_per_pixel: u32,
    /// Imported resources (swapchain, history) are never aliased.
    pub imported: bool,
}

impl ResourcePlan {
    pub fn bytes(&self) -> u64 {
        self.width.max(1) as u64 * self.height.max(1) as u64 * self.bytes_per_pixel.max(1) as u64
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PassPlan {
    pub name: String,
    pub reads: Vec<String>,
    pub writes: Vec<String>,
    /// Explicit ordering dependencies on other passes.
    pub after: Vec<String>,
    pub draw_calls_estimate: u32,
}

impl PassPlan {
    pub fn new(name: &str) -> PassPlan {
        PassPlan {
            name: name.to_string(),
            reads: Vec::new(),
            writes: Vec::new(),
            after: Vec::new(),
            draw_calls_estimate: 0,
        }
    }
    pub fn reads(mut self, resource: &str) -> Self {
        self.reads.push(resource.to_string());
        self
    }
    pub fn writes(mut self, resource: &str) -> Self {
        self.writes.push(resource.to_string());
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum GraphError {
    DuplicatePass(String),
    DuplicateResource(String),
    UnknownResource { pass: String, resource: String },
    UnknownDependency { pass: String, dependency: String },
    Cycle(Vec<String>),
    ReadBeforeWrite { pass: String, resource: String },
    SelfDependency(String),
}

impl std::fmt::Display for GraphError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GraphError::DuplicatePass(n) => write!(f, "duplicate pass {n}"),
            GraphError::DuplicateResource(n) => write!(f, "duplicate resource {n}"),
            GraphError::UnknownResource { pass, resource } => {
                write!(f, "pass {pass} references unknown resource {resource}")
            }
            GraphError::UnknownDependency { pass, dependency } => {
                write!(f, "pass {pass} depends on unknown pass {dependency}")
            }
            GraphError::Cycle(path) => write!(f, "pass cycle through {path:?}"),
            GraphError::ReadBeforeWrite { pass, resource } => {
                write!(f, "pass {pass} reads {resource} before any write")
            }
            GraphError::SelfDependency(n) => write!(f, "pass {n} depends on itself"),
        }
    }
}
impl std::error::Error for GraphError {}

#[derive(Debug, Clone, Default)]
pub struct RenderGraphPlan {
    pub resources: Vec<ResourcePlan>,
    pub passes: Vec<PassPlan>,
}

impl RenderGraphPlan {
    /// Validate structure and return passes in execution order.
    /// Dependencies come from `after` edges plus read-after-write
    /// edges (reader after the most recent writer in declared order
    /// is not assumed; every writer precedes every reader, which is
    /// conservative and cycle-checked).
    pub fn compile(&self) -> Result<Vec<String>, GraphError> {
        let mut resource_names: BTreeSet<&str> = BTreeSet::new();
        for resource in &self.resources {
            if !resource_names.insert(resource.name.as_str()) {
                return Err(GraphError::DuplicateResource(resource.name.clone()));
            }
        }
        let mut pass_names: BTreeSet<&str> = BTreeSet::new();
        for pass in &self.passes {
            if !pass_names.insert(pass.name.as_str()) {
                return Err(GraphError::DuplicatePass(pass.name.clone()));
            }
            for resource in pass.reads.iter().chain(pass.writes.iter()) {
                if !resource_names.contains(resource.as_str()) {
                    return Err(GraphError::UnknownResource {
                        pass: pass.name.clone(),
                        resource: resource.clone(),
                    });
                }
            }
            for dependency in &pass.after {
                if dependency == &pass.name {
                    return Err(GraphError::SelfDependency(pass.name.clone()));
                }
                if !self.passes.iter().any(|p| &p.name == dependency) {
                    return Err(GraphError::UnknownDependency {
                        pass: pass.name.clone(),
                        dependency: dependency.clone(),
                    });
                }
            }
        }
        // Read-before-write: a read of a non-imported resource needs
        // at least one writer somewhere in the graph.
        let written: BTreeSet<&str> = self
            .passes
            .iter()
            .flat_map(|p| p.writes.iter().map(|w| w.as_str()))
            .collect();
        let imported: BTreeSet<&str> = self
            .resources
            .iter()
            .filter(|r| r.imported)
            .map(|r| r.name.as_str())
            .collect();
        for pass in &self.passes {
            for read in &pass.reads {
                if !written.contains(read.as_str()) && !imported.contains(read.as_str()) {
                    return Err(GraphError::ReadBeforeWrite {
                        pass: pass.name.clone(),
                        resource: read.clone(),
                    });
                }
            }
        }
        // Edges: writer -> reader, and `after` dependencies.
        let mut edges: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        let mut indegree: BTreeMap<&str, usize> =
            self.passes.iter().map(|p| (p.name.as_str(), 0)).collect();
        let mut edge_pairs: Vec<(&str, &str)> = Vec::new();
        for pass in &self.passes {
            for dependency in &pass.after {
                edge_pairs.push((dependency.as_str(), pass.name.as_str()));
            }
        }
        for writer in &self.passes {
            for reader in &self.passes {
                if writer.name == reader.name {
                    continue;
                }
                let shared = writer
                    .writes
                    .iter()
                    .any(|w| reader.reads.contains(w));
                if shared {
                    edge_pairs.push((writer.name.as_str(), reader.name.as_str()));
                }
            }
        }
        for (from, to) in edge_pairs {
            if from != to && edges.entry(from).or_default().insert(to) {
                *indegree.get_mut(to).unwrap() += 1;
            }
        }
        // Kahn with name-ordered ready set: deterministic schedule.
        let mut ready: BTreeSet<&str> = indegree
            .iter()
            .filter(|(_, d)| **d == 0)
            .map(|(name, _)| *name)
            .collect();
        let mut order: Vec<String> = Vec::new();
        while let Some(name) = ready.iter().next().copied() {
            ready.remove(name);
            order.push(name.to_string());
            if let Some(targets) = edges.get(name) {
                for target in targets {
                    let degree = indegree.get_mut(target).unwrap();
                    *degree -= 1;
                    if *degree == 0 {
                        ready.insert(target);
                    }
                }
            }
        }
        if order.len() != self.passes.len() {
            let remaining: Vec<String> = indegree
                .iter()
                .filter(|(_, d)| **d > 0)
                .map(|(name, _)| name.to_string())
                .collect();
            return Err(GraphError::Cycle(remaining));
        }
        Ok(order)
    }

    /// First/last pass index (in execution order) touching each
    /// resource; imported resources span the whole frame.
    pub fn lifetimes(&self, order: &[String]) -> BTreeMap<String, (usize, usize)> {
        let pass_by_name: HashMap<&str, &PassPlan> =
            self.passes.iter().map(|p| (p.name.as_str(), p)).collect();
        let mut lifetimes: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        for (index, name) in order.iter().enumerate() {
            let pass = pass_by_name[name.as_str()];
            for resource in pass.reads.iter().chain(pass.writes.iter()) {
                let entry = lifetimes.entry(resource.clone()).or_insert((index, index));
                entry.0 = entry.0.min(index);
                entry.1 = entry.1.max(index);
            }
        }
        for resource in &self.resources {
            if resource.imported {
                lifetimes.insert(
                    resource.name.clone(),
                    (0, order.len().saturating_sub(1)),
                );
            }
        }
        lifetimes
    }

    /// Greedy transient aliasing: resources with non-overlapping
    /// lifetimes and compatible kind share a memory slot sized to
    /// the largest member. Returns slot assignment + total bytes.
    pub fn aliasing_plan(&self, order: &[String]) -> (BTreeMap<String, usize>, u64) {
        let lifetimes = self.lifetimes(order);
        let mut transients: Vec<&ResourcePlan> = self
            .resources
            .iter()
            .filter(|r| !r.imported && lifetimes.contains_key(&r.name))
            .collect();
        // Largest first for tighter packing; name breaks ties.
        transients.sort_by(|a, b| b.bytes().cmp(&a.bytes()).then(a.name.cmp(&b.name)));
        let mut slots: Vec<(ResourceKindPlan, Vec<(usize, usize)>, u64)> = Vec::new();
        let mut assignment: BTreeMap<String, usize> = BTreeMap::new();
        for resource in transients {
            let life = lifetimes[&resource.name];
            let mut placed = None;
            for (index, (kind, lives, size)) in slots.iter_mut().enumerate() {
                if *kind != resource.kind {
                    continue;
                }
                let overlaps = lives.iter().any(|(s, e)| life.0 <= *e && *s <= life.1);
                if !overlaps {
                    lives.push(life);
                    *size = (*size).max(resource.bytes());
                    placed = Some(index);
                    break;
                }
            }
            let index = match placed {
                Some(index) => index,
                None => {
                    slots.push((resource.kind, vec![life], resource.bytes()));
                    slots.len() - 1
                }
            };
            assignment.insert(resource.name.clone(), index);
        }
        let total = slots.iter().map(|(_, _, size)| size).sum();
        (assignment, total)
    }

    /// Naive total if nothing were aliased (for savings reports).
    pub fn transient_bytes_unaliased(&self, order: &[String]) -> u64 {
        let lifetimes = self.lifetimes(order);
        self.resources
            .iter()
            .filter(|r| !r.imported && lifetimes.contains_key(&r.name))
            .map(|r| r.bytes())
            .sum()
    }

    pub fn total_draw_estimate(&self) -> u32 {
        self.passes.iter().map(|p| p.draw_calls_estimate).sum()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessPlan {
    Read,
    Write,
    ReadWrite,
}

/// Barrier needed between two consecutive accesses to one resource.
pub fn barrier_needed(before: AccessPlan, after: AccessPlan) -> bool {
    matches!(
        (before, after),
        (AccessPlan::Write, _)
            | (AccessPlan::ReadWrite, _)
            | (AccessPlan::Read, AccessPlan::Write)
            | (AccessPlan::Read, AccessPlan::ReadWrite)
    )
}

// ---- Backend capability tiers (C12/C13) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BackendTierPlan {
    WebGl2Fallback,
    WebGpuBaseline,
    NativeFull,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CapabilityPlan {
    pub compute_shaders: bool,
    pub storage_buffers: bool,
    pub timestamp_queries: bool,
    pub max_texture_size: u32,
    pub max_color_attachments: u32,
    pub bc_compression: bool,
    pub astc_compression: bool,
}

impl CapabilityPlan {
    pub fn tier(&self) -> BackendTierPlan {
        if self.compute_shaders && self.storage_buffers && self.max_texture_size >= 8192 {
            BackendTierPlan::NativeFull
        } else if self.storage_buffers || self.max_texture_size >= 4096 {
            BackendTierPlan::WebGpuBaseline
        } else {
            BackendTierPlan::WebGl2Fallback
        }
    }
    /// Feature downgrades required on this capability set, named so
    /// the UI/docs can state the quality loss honestly (D34).
    pub fn downgrades(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if !self.compute_shaders {
            out.push("gpu-particles->cpu");
            out.push("compute-post->fragment-post");
        }
        if !self.storage_buffers {
            out.push("instancing->uniform-batches");
        }
        if !self.timestamp_queries {
            out.push("gpu-timings->cpu-estimates");
        }
        if self.max_color_attachments < 4 {
            out.push("deferred-gbuffer->forward");
        }
        if !self.bc_compression && !self.astc_compression {
            out.push("compressed-textures->rgba8");
        }
        out
    }
    pub fn clamp_texture_size(&self, requested: u32) -> u32 {
        requested.min(self.max_texture_size.max(256))
    }
}

// ---- Debug views (C20) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugViewPlan {
    Final,
    Albedo,
    Normals,
    Roughness,
    Metallic,
    Depth,
    Overdraw,
    CascadeSplit,
    LightCount,
    UvChecker,
}

impl DebugViewPlan {
    pub fn all() -> [DebugViewPlan; 10] {
        [
            DebugViewPlan::Final,
            DebugViewPlan::Albedo,
            DebugViewPlan::Normals,
            DebugViewPlan::Roughness,
            DebugViewPlan::Metallic,
            DebugViewPlan::Depth,
            DebugViewPlan::Overdraw,
            DebugViewPlan::CascadeSplit,
            DebugViewPlan::LightCount,
            DebugViewPlan::UvChecker,
        ]
    }
    pub fn as_str(self) -> &'static str {
        match self {
            DebugViewPlan::Final => "final",
            DebugViewPlan::Albedo => "albedo",
            DebugViewPlan::Normals => "normals",
            DebugViewPlan::Roughness => "roughness",
            DebugViewPlan::Metallic => "metallic",
            DebugViewPlan::Depth => "depth",
            DebugViewPlan::Overdraw => "overdraw",
            DebugViewPlan::CascadeSplit => "cascade-split",
            DebugViewPlan::LightCount => "light-count",
            DebugViewPlan::UvChecker => "uv-checker",
        }
    }
    pub fn parse(text: &str) -> Option<DebugViewPlan> {
        DebugViewPlan::all()
            .into_iter()
            .find(|view| view.as_str() == text)
    }
    /// False-color ramp for scalar debug views (blue->green->red).
    pub fn false_color(value: f32) -> [f32; 3] {
        let v = value.clamp(0.0, 1.0);
        if v < 0.5 {
            [0.0, v * 2.0, 1.0 - v * 2.0]
        } else {
            [(v - 0.5) * 2.0, 1.0 - (v - 0.5) * 2.0, 0.0]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resource(name: &str, imported: bool) -> ResourcePlan {
        ResourcePlan {
            name: name.into(),
            kind: ResourceKindPlan::ColorTarget,
            width: 1920,
            height: 1080,
            bytes_per_pixel: 8,
            imported,
        }
    }

    fn sample_graph() -> RenderGraphPlan {
        RenderGraphPlan {
            resources: vec![
                resource("shadow", false),
                resource("hdr", false),
                resource("swapchain", true),
            ],
            passes: vec![
                PassPlan::new("post").reads("hdr").writes("swapchain"),
                PassPlan::new("opaque").reads("shadow").writes("hdr"),
                PassPlan::new("shadow-pass").writes("shadow"),
            ],
        }
    }

    #[test]
    fn compile_orders_writers_before_readers() {
        let order = sample_graph().compile().unwrap();
        assert_eq!(order, vec!["shadow-pass", "opaque", "post"]);
    }

    #[test]
    fn compile_rejects_cycle_and_read_before_write() {
        let mut graph = sample_graph();
        graph.passes[2].after = vec!["post".into()];
        assert!(matches!(graph.compile(), Err(GraphError::Cycle(_))));
        let orphan = RenderGraphPlan {
            resources: vec![resource("hdr", false)],
            passes: vec![PassPlan::new("post").reads("hdr")],
        };
        assert!(matches!(
            orphan.compile(),
            Err(GraphError::ReadBeforeWrite { .. })
        ));
    }

    #[test]
    fn aliasing_reuses_non_overlapping_transients() {
        let graph = RenderGraphPlan {
            resources: vec![
                resource("a", false),
                resource("b", false),
                resource("out", true),
            ],
            passes: vec![
                PassPlan::new("p1").writes("a"),
                PassPlan::new("p2").reads("a").writes("out"),
                PassPlan::new("p3").writes("b"),
                PassPlan::new("p4").reads("b").writes("out"),
            ],
        };
        let order = graph.compile().unwrap();
        let (assignment, total) = graph.aliasing_plan(&order);
        assert_eq!(assignment["a"], assignment["b"]);
        assert!(total < graph.transient_bytes_unaliased(&order));
    }

    #[test]
    fn barriers() {
        assert!(!barrier_needed(AccessPlan::Read, AccessPlan::Read));
        assert!(barrier_needed(AccessPlan::Write, AccessPlan::Read));
        assert!(barrier_needed(AccessPlan::Read, AccessPlan::Write));
    }

    #[test]
    fn capability_tiers_and_downgrades() {
        let full = CapabilityPlan {
            compute_shaders: true,
            storage_buffers: true,
            timestamp_queries: true,
            max_texture_size: 16384,
            max_color_attachments: 8,
            bc_compression: true,
            astc_compression: false,
        };
        assert_eq!(full.tier(), BackendTierPlan::NativeFull);
        assert!(full.downgrades().is_empty());
        let weak = CapabilityPlan {
            max_texture_size: 2048,
            max_color_attachments: 1,
            ..CapabilityPlan::default()
        };
        assert_eq!(weak.tier(), BackendTierPlan::WebGl2Fallback);
        assert!(weak.downgrades().contains(&"gpu-particles->cpu"));
        assert_eq!(weak.clamp_texture_size(8192), 2048);
    }

    #[test]
    fn debug_views_round_trip() {
        for view in DebugViewPlan::all() {
            assert_eq!(DebugViewPlan::parse(view.as_str()), Some(view));
        }
        assert_eq!(DebugViewPlan::false_color(0.0), [0.0, 0.0, 1.0]);
        assert_eq!(DebugViewPlan::false_color(1.0), [1.0, 0.0, 0.0]);
    }
}
