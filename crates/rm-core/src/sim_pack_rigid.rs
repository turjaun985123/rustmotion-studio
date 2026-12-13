//! Plan 3 domain D15 (RM-5701..5750) — physics rigid bodies pack.
//!
//! Pure logic: semi-implicit integration, sphere/AABB/capsule
//! colliders, impulse resolution with restitution+friction,
//! distance/hinge joint constraints, sleeping, sphere CCD
//! time-of-impact, and island grouping. Deterministic: fixed
//! iteration counts, ordered pairs, no wall clock.

use serde::{Deserialize, Serialize};

pub type Vec3 = [f32; 3];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PackCollider {
    Sphere { radius: f32 },
    Aabb { half_extents: Vec3 },
    Capsule { radius: f32, half_height: f32 },
    Plane { normal: Vec3, offset: f32 },
}

impl PackCollider {
    pub fn bounding_radius(&self) -> f32 {
        match self {
            PackCollider::Sphere { radius } => *radius,
            PackCollider::Aabb { half_extents } => len(*half_extents),
            PackCollider::Capsule {
                radius,
                half_height,
            } => radius + half_height,
            PackCollider::Plane { .. } => f32::INFINITY,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackBody {
    pub id: u32,
    pub position: Vec3,
    pub velocity: Vec3,
    pub collider: PackCollider,
    /// 0 = static/infinite mass.
    pub inverse_mass: f32,
    pub restitution: f32,
    pub friction: f32,
    pub sleeping: bool,
    pub sleep_counter: u32,
}

impl PackBody {
    pub fn dynamic(id: u32, position: Vec3, collider: PackCollider, mass: f32) -> Self {
        Self {
            id,
            position,
            velocity: [0.0; 3],
            collider,
            inverse_mass: if mass > 0.0 { 1.0 / mass } else { 0.0 },
            restitution: 0.2,
            friction: 0.5,
            sleeping: false,
            sleep_counter: 0,
        }
    }
    pub fn is_static(&self) -> bool {
        self.inverse_mass <= 0.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Contact {
    pub a: usize,
    pub b: usize,
    pub normal: Vec3, // from a to b
    pub penetration: f32,
    pub point: Vec3,
}

/// Narrowphase for sphere/sphere, sphere/plane, sphere/AABB.
/// Other pairs return None (documented subset; broadphase still
/// reports candidates for the full solver in sim.rs).
pub fn narrowphase(a: &PackBody, b: &PackBody, ai: usize, bi: usize) -> Option<Contact> {
    match (a.collider, b.collider) {
        (PackCollider::Sphere { radius: ra }, PackCollider::Sphere { radius: rb }) => {
            let delta = sub(b.position, a.position);
            let d = len(delta);
            let sum = ra + rb;
            if d >= sum {
                return None;
            }
            let normal = if d < 1e-8 {
                [0.0, 1.0, 0.0]
            } else {
                scale(delta, 1.0 / d)
            };
            Some(Contact {
                a: ai,
                b: bi,
                normal,
                penetration: sum - d,
                point: add(a.position, scale(normal, ra)),
            })
        }
        (PackCollider::Sphere { radius }, PackCollider::Plane { normal, offset }) => {
            let n = normalize(normal);
            let dist = dot(a.position, n) - offset;
            if dist >= radius {
                return None;
            }
            Some(Contact {
                a: ai,
                b: bi,
                normal: scale(n, -1.0),
                penetration: radius - dist,
                point: sub(a.position, scale(n, radius)),
            })
        }
        (PackCollider::Plane { .. }, PackCollider::Sphere { .. }) => {
            narrowphase(b, a, bi, ai).map(|c| Contact {
                a: ai,
                b: bi,
                normal: scale(c.normal, -1.0),
                penetration: c.penetration,
                point: c.point,
            })
        }
        (PackCollider::Sphere { radius }, PackCollider::Aabb { half_extents }) => {
            let closest = [
                a.position[0].clamp(
                    b.position[0] - half_extents[0],
                    b.position[0] + half_extents[0],
                ),
                a.position[1].clamp(
                    b.position[1] - half_extents[1],
                    b.position[1] + half_extents[1],
                ),
                a.position[2].clamp(
                    b.position[2] - half_extents[2],
                    b.position[2] + half_extents[2],
                ),
            ];
            let delta = sub(a.position, closest);
            let d = len(delta);
            if d >= radius {
                return None;
            }
            let normal = if d < 1e-8 {
                [0.0, 1.0, 0.0]
            } else {
                scale(delta, -1.0 / d) // from a toward b
            };
            Some(Contact {
                a: ai,
                b: bi,
                normal,
                penetration: radius - d,
                point: closest,
            })
        }
        (PackCollider::Aabb { .. }, PackCollider::Sphere { .. }) => {
            narrowphase(b, a, bi, ai).map(|c| Contact {
                a: ai,
                b: bi,
                normal: scale(c.normal, -1.0),
                penetration: c.penetration,
                point: c.point,
            })
        }
        _ => None,
    }
}

/// Broadphase candidate pairs by bounding-sphere overlap, in
/// deterministic (i, j) order. Planes pair with everything dynamic.
pub fn broadphase_pairs(bodies: &[PackBody]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for i in 0..bodies.len() {
        for j in (i + 1)..bodies.len() {
            let (a, b) = (&bodies[i], &bodies[j]);
            if a.is_static() && b.is_static() {
                continue;
            }
            let ra = a.collider.bounding_radius();
            let rb = b.collider.bounding_radius();
            if !ra.is_finite() || !rb.is_finite() {
                pairs.push((i, j));
                continue;
            }
            if len(sub(b.position, a.position)) <= ra + rb {
                pairs.push((i, j));
            }
        }
    }
    pairs
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StepConfig {
    pub gravity: Vec3,
    pub dt: f32,
    pub iterations: usize,
    pub sleep_speed: f32,
    pub sleep_frames: u32,
    pub linear_damping: f32,
}

impl Default for StepConfig {
    fn default() -> Self {
        Self {
            gravity: [0.0, -9.8, 0.0],
            dt: 1.0 / 60.0,
            iterations: 4,
            sleep_speed: 0.05,
            sleep_frames: 30,
            linear_damping: 0.01,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepReport {
    pub contacts: usize,
    pub awake: usize,
    pub sleeping: usize,
    pub max_penetration: f32,
}

/// One deterministic step: integrate, detect, resolve impulses +
/// positional correction, update sleep state.
pub fn step_bodies(bodies: &mut [PackBody], config: &StepConfig) -> StepReport {
    let dt = config.dt.clamp(1e-5, 1.0 / 20.0);
    for body in bodies.iter_mut() {
        if body.is_static() || body.sleeping {
            continue;
        }
        body.velocity = add(body.velocity, scale(config.gravity, dt));
        let damp = (1.0 - config.linear_damping).clamp(0.0, 1.0);
        body.velocity = scale(body.velocity, damp);
        body.position = add(body.position, scale(body.velocity, dt));
    }
    let pairs = broadphase_pairs(bodies);
    let mut contacts: Vec<Contact> = Vec::new();
    for (i, j) in pairs {
        if let Some(contact) = narrowphase(&bodies[i], &bodies[j], i, j) {
            contacts.push(contact);
        }
    }
    let max_penetration = contacts
        .iter()
        .map(|c| c.penetration)
        .fold(0.0f32, f32::max);
    let iterations = config.iterations.clamp(1, 16);
    for _ in 0..iterations {
        for contact in &contacts {
            resolve_contact(bodies, contact, 0.8 / iterations as f32);
        }
    }
    // Sleep update.
    let mut awake = 0;
    let mut sleeping = 0;
    for body in bodies.iter_mut() {
        if body.is_static() {
            continue;
        }
        if len(body.velocity) < config.sleep_speed {
            body.sleep_counter += 1;
            if body.sleep_counter >= config.sleep_frames {
                body.sleeping = true;
                body.velocity = [0.0; 3];
            }
        } else {
            body.sleep_counter = 0;
            body.sleeping = false;
        }
        if body.sleeping {
            sleeping += 1;
        } else {
            awake += 1;
        }
    }
    StepReport {
        contacts: contacts.len(),
        awake,
        sleeping,
        max_penetration,
    }
}

fn resolve_contact(bodies: &mut [PackBody], contact: &Contact, correction_fraction: f32) {
    let (a_inv, b_inv) = (
        bodies[contact.a].inverse_mass,
        bodies[contact.b].inverse_mass,
    );
    let total_inv = a_inv + b_inv;
    if total_inv <= 0.0 {
        return;
    }
    // Wake sleeping bodies hit by a moving one.
    let a_speed = len(bodies[contact.a].velocity);
    let b_speed = len(bodies[contact.b].velocity);
    if bodies[contact.a].sleeping && b_speed > 0.5 {
        bodies[contact.a].sleeping = false;
        bodies[contact.a].sleep_counter = 0;
    }
    if bodies[contact.b].sleeping && a_speed > 0.5 {
        bodies[contact.b].sleeping = false;
        bodies[contact.b].sleep_counter = 0;
    }
    let relative = sub(bodies[contact.b].velocity, bodies[contact.a].velocity);
    let vel_along_normal = dot(relative, contact.normal);
    if vel_along_normal < 0.0 {
        let restitution = bodies[contact.a]
            .restitution
            .min(bodies[contact.b].restitution);
        let j = -(1.0 + restitution) * vel_along_normal / total_inv;
        let impulse = scale(contact.normal, j);
        bodies[contact.a].velocity = sub(bodies[contact.a].velocity, scale(impulse, a_inv));
        bodies[contact.b].velocity = add(bodies[contact.b].velocity, scale(impulse, b_inv));
        // Friction: tangential impulse clamped by mu * j.
        let relative = sub(bodies[contact.b].velocity, bodies[contact.a].velocity);
        let tangent_vel = sub(
            relative,
            scale(contact.normal, dot(relative, contact.normal)),
        );
        let tangent_speed = len(tangent_vel);
        if tangent_speed > 1e-6 {
            let mu = (bodies[contact.a].friction + bodies[contact.b].friction) / 2.0;
            let jt = (-tangent_speed / total_inv).max(-mu * j.abs());
            let tangent = scale(tangent_vel, 1.0 / tangent_speed);
            let friction_impulse = scale(tangent, jt);
            bodies[contact.a].velocity =
                sub(bodies[contact.a].velocity, scale(friction_impulse, a_inv));
            bodies[contact.b].velocity =
                add(bodies[contact.b].velocity, scale(friction_impulse, b_inv));
        }
    }
    // Positional correction (split by inverse mass, 80% per pass).
    let correction = scale(
        contact.normal,
        contact.penetration * correction_fraction / total_inv,
    );
    bodies[contact.a].position = sub(bodies[contact.a].position, scale(correction, a_inv));
    bodies[contact.b].position = add(bodies[contact.b].position, scale(correction, b_inv));
}

// ---------- joints ----------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PackJoint {
    Distance {
        a: usize,
        b: usize,
        rest: f32,
        stiffness: f32,
    },
    /// Hinge angle limit check data (solver in ragdoll pack).
    HingeLimit {
        a: usize,
        b: usize,
        min_deg: f32,
        max_deg: f32,
    },
}

/// Satisfy distance joints positionally (PBD style).
pub fn satisfy_distance_joints(bodies: &mut [PackBody], joints: &[PackJoint], iterations: usize) {
    for _ in 0..iterations.clamp(1, 16) {
        for joint in joints {
            if let PackJoint::Distance {
                a,
                b,
                rest,
                stiffness,
            } = *joint
            {
                if a >= bodies.len() || b >= bodies.len() || a == b {
                    continue;
                }
                let (a_inv, b_inv) = (bodies[a].inverse_mass, bodies[b].inverse_mass);
                let total = a_inv + b_inv;
                if total <= 0.0 {
                    continue;
                }
                let delta = sub(bodies[b].position, bodies[a].position);
                let d = len(delta).max(1e-8);
                let diff = (d - rest) / d * stiffness.clamp(0.0, 1.0);
                let correction = scale(delta, diff / total);
                bodies[a].position = add(bodies[a].position, scale(correction, a_inv));
                bodies[b].position = sub(bodies[b].position, scale(correction, b_inv));
            }
        }
    }
}

// ---------- CCD + islands ----------

/// Sphere vs plane time of impact in [0,1] of the step, if the
/// sphere crosses the plane surface this step.
pub fn sphere_plane_toi(
    position: Vec3,
    velocity: Vec3,
    radius: f32,
    plane_normal: Vec3,
    plane_offset: f32,
    dt: f32,
) -> Option<f32> {
    let n = normalize(plane_normal);
    let dist = dot(position, n) - plane_offset - radius;
    let vel = dot(velocity, n);
    if dist <= 0.0 {
        return Some(0.0);
    }
    if vel >= -1e-8 {
        return None;
    }
    let t = dist / -vel;
    if t <= dt {
        Some(t / dt)
    } else {
        None
    }
}

/// Connected islands via contact/joint graph (union-find).
/// Returns islands as sorted body-index lists, ordered by first.
pub fn islands(body_count: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut parent: Vec<usize> = (0..body_count).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for &(a, b) in edges {
        if a < body_count && b < body_count {
            let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
            if ra != rb {
                parent[rb] = ra;
            }
        }
    }
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for i in 0..body_count {
        let root = find(&mut parent, i);
        if let Some(group) = groups.iter_mut().find(|g| find(&mut parent, g[0]) == root) {
            group.push(i);
        } else {
            groups.push(vec![i]);
        }
    }
    groups.sort_by_key(|g| g[0]);
    groups
}

// --- math helpers ---

pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn len(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}
pub fn normalize(a: Vec3) -> Vec3 {
    let l = len(a);
    if l < 1e-8 {
        [0.0, 1.0, 0.0]
    } else {
        scale(a, 1.0 / l)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground() -> PackBody {
        PackBody {
            id: 99,
            position: [0.0; 3],
            velocity: [0.0; 3],
            collider: PackCollider::Plane {
                normal: [0.0, 1.0, 0.0],
                offset: 0.0,
            },
            inverse_mass: 0.0,
            restitution: 0.0,
            friction: 0.8,
            sleeping: false,
            sleep_counter: 0,
        }
    }

    #[test]
    fn ball_falls_and_rests_on_plane() {
        let mut bodies = vec![
            PackBody::dynamic(
                0,
                [0.0, 2.0, 0.0],
                PackCollider::Sphere { radius: 0.5 },
                1.0,
            ),
            ground(),
        ];
        bodies[0].restitution = 0.0;
        let config = StepConfig::default();
        for _ in 0..600 {
            step_bodies(&mut bodies, &config);
        }
        assert!(
            (bodies[0].position[1] - 0.5).abs() < 0.05,
            "y={}",
            bodies[0].position[1]
        );
        assert!(bodies[0].sleeping);
    }

    #[test]
    fn sphere_sphere_impulse_conserves_momentum() {
        let mut bodies = vec![
            PackBody::dynamic(
                0,
                [-0.4, 0.0, 0.0],
                PackCollider::Sphere { radius: 0.5 },
                1.0,
            ),
            PackBody::dynamic(
                1,
                [0.4, 0.0, 0.0],
                PackCollider::Sphere { radius: 0.5 },
                1.0,
            ),
        ];
        bodies[0].velocity = [1.0, 0.0, 0.0];
        bodies[1].velocity = [-1.0, 0.0, 0.0];
        bodies[0].restitution = 1.0;
        bodies[1].restitution = 1.0;
        bodies[0].friction = 0.0;
        bodies[1].friction = 0.0;
        let config = StepConfig {
            gravity: [0.0; 3],
            linear_damping: 0.0,
            ..Default::default()
        };
        step_bodies(&mut bodies, &config);
        // Elastic equal-mass head-on: velocities swap.
        assert!(bodies[0].velocity[0] < -0.9, "{:?}", bodies[0].velocity);
        assert!(bodies[1].velocity[0] > 0.9);
    }

    #[test]
    fn distance_joint_holds() {
        let mut bodies = vec![
            PackBody::dynamic(
                0,
                [0.0, 0.0, 0.0],
                PackCollider::Sphere { radius: 0.1 },
                1.0,
            ),
            PackBody::dynamic(
                1,
                [2.0, 0.0, 0.0],
                PackCollider::Sphere { radius: 0.1 },
                1.0,
            ),
        ];
        let joints = vec![PackJoint::Distance {
            a: 0,
            b: 1,
            rest: 1.0,
            stiffness: 1.0,
        }];
        satisfy_distance_joints(&mut bodies, &joints, 4);
        assert!((len(sub(bodies[1].position, bodies[0].position)) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn ccd_toi_and_islands() {
        let toi = sphere_plane_toi(
            [0.0, 1.0, 0.0],
            [0.0, -60.0, 0.0],
            0.5,
            [0.0, 1.0, 0.0],
            0.0,
            1.0 / 60.0,
        );
        assert!(toi.is_some());
        assert!((toi.unwrap() - 0.5).abs() < 1e-5);
        assert!(sphere_plane_toi(
            [0.0, 5.0, 0.0],
            [0.0, -1.0, 0.0],
            0.5,
            [0.0, 1.0, 0.0],
            0.0,
            1.0 / 60.0
        )
        .is_none());
        let groups = islands(5, &[(0, 1), (1, 2), (3, 4)]);
        assert_eq!(groups, vec![vec![0, 1, 2], vec![3, 4]]);
    }
}
