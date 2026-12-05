//! Places props on the asteroid in layers. Heroes go on lobe tips, then
//! resource patches, then clusters around hubs, then solar honeycombs, then
//! more buildings grown off the existing ones. Pipes join them in a tree

use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec3};

use super::asteroid::AsteroidShape;
use super::mesh::Mesh;
use super::noise::Rng;
use super::props::Kind;
use super::shapes::{ball, capsule_disc, sweep};
use super::theme::{Recipe, Theme};

/// Ground under a footprint that bends more than this many degrees beyond
/// the curve of a sphere is rejected
const MAX_SLOPE_DEG: f32 = 28.0;

/// Ground whose normal leans further than this from the radial direction
/// is rejected, so buildings never stand sideways
const MAX_TILT_DEG: f32 = 50.0;

/// World size of every solar panel
const SOLAR_SCALE: f32 = 0.35;

/// World size of the extractor at the center of a resource patch
const PATCH_EXTRACTOR: f32 = 0.45;

/// Pipe tube radius in world units
const PIPE_RADIUS: f32 = 0.12;

/// Pipes longer than this angle in radians are left out so they stay local
const MAX_PIPE_ANGLE: f32 = 0.9;

/// Pipes between two hubs may run longer, so clusters join into one network
const HUB_PIPE_ANGLE: f32 = 1.5;

/// Smallest angle between two spread thrusters, so they ring the body
const THRUSTER_SPREAD: f32 = 0.9;

/// Density above which some themes cover the body in thrusters
const SPIKY_DENSITY: f32 = 0.7;

/// Glow of the fairy lights along pipes
const PIPE_LIGHT_GLOW: f32 = 2.5;

/// Structure controls shown in the sidebar
#[derive(Clone, Copy, PartialEq)]
pub struct PropParams {
    /// 0 is mostly bare rock and 1 is covered
    pub density: f32,
    pub pipes: bool,
    pub patches: bool,
    /// Sets the mix of props, like an outpost or a garden
    pub theme: Theme,
}

impl Default for PropParams {
    fn default() -> Self {
        PropParams {
            density: 0.5,
            pipes: true,
            patches: true,
            theme: Theme::Outpost,
        }
    }
}

impl PropParams {
    /// Keeps the sliders and rolls the theme from `seed`
    pub fn with_seed(self, seed: u64) -> Self {
        PropParams {
            theme: Theme::random(seed),
            ..self
        }
    }
}

/// One placed prop
pub struct Site {
    pub kind: Kind,
    pub dir: Vec3,
    pub transform: Mat4,
}

struct Placer<'a> {
    shape: &'a AsteroidShape,
    rng: Rng,
    /// Taken ground as a direction and an angular radius
    occupied: Vec<(Vec3, f32)>,
    sites: Vec<Site>,
}

impl Placer<'_> {
    /// Angular radius covered by a prop of `kind` at world `scale`
    fn footprint(&self, kind: Kind, scale: f32, dir: Vec3) -> f32 {
        kind.footprint() * scale / self.shape.radius(dir)
    }

    /// Whether ground of angular radius `angle` around `dir` is level,
    /// outside craters, and free. Level means each probe normal is within
    /// `slope` of the center normal, on top of the turn a sphere would have
    /// over that distance. Smooth tilted ground on a stretched lobe passes
    /// and terrace risers and creases fail
    fn fits(&self, dir: Vec3, angle: f32, slope: f32) -> bool {
        let max_tilt = MAX_TILT_DEG.to_radians().cos();
        let center = self.shape.normal(dir);
        let (t1, t2) = dir.any_orthonormal_pair();
        let probes = [Vec3::ZERO, t1, -t1, t2, -t2].map(|t| (dir + t * angle.tan()).normalize());
        let level = probes.iter().all(|&d| {
            let n = self.shape.normal(d);
            !self.shape.blocked(d)
                && n.dot(d) >= max_tilt
                && angle_between(n, center) <= slope.to_radians() + angle
        });
        level
            && self
                .occupied
                .iter()
                .all(|&(d, a)| angle_between(d, dir) >= (a + angle) * 0.95)
    }

    /// Places a prop if it fits. `frame` fixes the rotation around the
    /// normal, otherwise the yaw is random
    fn try_place(&mut self, kind: Kind, dir: Vec3, scale: f32, frame: Option<Quat>) -> bool {
        let dir = dir.normalize();
        let angle = self.footprint(kind, scale, dir);
        let slope = if matches!(kind, Kind::Dock | Kind::Thruster) {
            35.0
        } else {
            MAX_SLOPE_DEG
        };
        if !self.fits(dir, angle, slope) {
            return false;
        }
        self.put(kind, dir, scale, angle, frame);
        true
    }

    /// Places a prop without checking the ground
    fn put(&mut self, kind: Kind, dir: Vec3, scale: f32, angle: f32, frame: Option<Quat>) {
        let up = self.shape.normal(dir);
        let rotation = match frame {
            Some(q) => Quat::from_rotation_arc(q * Vec3::Y, up) * q,
            None => {
                Quat::from_rotation_arc(Vec3::Y, up)
                    * Quat::from_rotation_y(self.rng.range(0.0, TAU))
            }
        };
        let transform = Mat4::from_scale_rotation_translation(
            Vec3::splat(scale),
            rotation,
            self.shape.surface(dir),
        );
        self.occupied.push((dir, angle));
        self.sites.push(Site {
            kind,
            dir,
            transform,
        });
    }

    /// A direction at angle `dist` from `center` in a random heading
    fn around(&mut self, center: Vec3, dist: f32) -> Vec3 {
        let (t1, t2) = center.any_orthonormal_pair();
        let a = self.rng.range(0.0, TAU);
        (center * dist.cos() + (t1 * a.cos() + t2 * a.sin()) * dist.sin()).normalize()
    }

    /// Open candidate directions ordered by distance from everything taken,
    /// farthest first
    fn open_spots(&self) -> Vec<Vec3> {
        let mut spots: Vec<(Vec3, f32)> = fibonacci(400)
            .into_iter()
            .filter(|&d| !self.shape.blocked(d))
            .map(|d| {
                let gap = self
                    .occupied
                    .iter()
                    .map(|&(o, a)| angle_between(o, d) - a)
                    .fold(f32::INFINITY, f32::min);
                (d, gap)
            })
            .collect();
        spots.sort_by(|a, b| b.1.total_cmp(&a.1));
        spots.into_iter().map(|(d, _)| d).collect()
    }

    /// A whole number from `lo` to `hi` inclusive
    fn roll(&mut self, (lo, hi): (u32, u32)) -> u32 {
        lo + (self.rng.next_u64() % (hi - lo + 1) as u64) as u32
    }

    fn kind_of(&mut self, kinds: &[Kind]) -> Kind {
        kinds[(self.rng.next_u64() % kinds.len() as u64) as usize]
    }

    /// Big docks and thrusters on lobe tips, so they break the silhouette.
    /// Sometimes the dock sits on the floor of the largest crater instead.
    /// Free craters can take a hatch, or an eye and horns on Nature seeds
    fn heroes(&mut self, recipe: &Recipe, thrusters: u32, density: f32) {
        let mut tips = self.shape.lobe_tips().into_iter();
        let mut craters = self.shape.craters().into_iter();
        if self.rng.next_f32() < recipe.dock {
            let in_crater = self.rng.next_f32() < 0.5;
            if let Some(crater) = in_crater.then(|| craters.next()).flatten() {
                // It does not use up a tip, so thrusters still get one
                self.fill_crater(Kind::Dock, crater, 0.85);
            } else {
                for tip in tips.by_ref() {
                    let scale = self.rng.range(1.5, 1.8);
                    if self.near_tip(Kind::Dock, tip, scale) {
                        break;
                    }
                }
            }
        }
        if self.rng.next_f32() < recipe.hatch
            && let Some(crater) = craters.next()
        {
            self.fill_crater(Kind::Hatch, crater, 0.8);
        }
        if recipe.crater_life {
            if let Some(crater) = craters.next() {
                self.fill_crater(Kind::Eye, crater, 0.65);
                self.horns(crater, 0.75);
            }
            if let Some(crater) = craters.next() {
                self.horns(crater, 0.3);
            }
        }
        let mut placed = 0;
        for tip in tips {
            if placed == thrusters {
                break;
            }
            let scale = self.rng.range(1.0, 1.2);
            if self.near_tip(Kind::Thruster, tip, scale) {
                placed += 1;
            }
        }
        if recipe.spiky && density > SPIKY_DENSITY {
            let extra = self.roll((4, 8));
            self.spread_thrusters(extra);
        }
    }

    /// Puts one prop in the middle of a crater floor, filling `fill` of it.
    /// It skips the ground check since craters are otherwise blocked
    fn fill_crater(&mut self, kind: Kind, (dir, floor): (Vec3, f32), fill: f32) {
        let angle = floor * fill;
        let scale = angle * self.shape.radius(dir) / kind.footprint();
        self.put(kind, dir, scale, angle, None);
    }

    /// Two to four horns growing out of a crater floor at `dist` of its
    /// radius from the center
    fn horns(&mut self, (dir, floor): (Vec3, f32), dist: f32) {
        let count = self.roll((2, 4));
        for _ in 0..count {
            let d = self.around(dir, floor * dist);
            let scale = self.rng.range(0.8, 1.1);
            let angle = self.footprint(Kind::Tentacle, scale, d);
            self.put(Kind::Tentacle, d, scale, angle, None);
        }
    }

    /// Extra thrusters spread over the body, most protruding spots first,
    /// so a full asteroid reads as a spiky ball
    fn spread_thrusters(&mut self, count: u32) {
        let mut spots: Vec<(Vec3, f32)> = fibonacci(300)
            .into_iter()
            .filter(|&d| !self.shape.blocked(d))
            .map(|d| (d, self.shape.radius(d)))
            .collect();
        spots.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut taken: Vec<Vec3> = self
            .sites
            .iter()
            .filter(|s| matches!(s.kind, Kind::Thruster | Kind::Dock))
            .map(|s| s.dir)
            .collect();
        let mut placed = 0;
        for (d, _) in spots {
            if placed == count {
                break;
            }
            if taken.iter().all(|&t| angle_between(t, d) > THRUSTER_SPREAD) {
                let scale = self.rng.range(0.9, 1.1);
                if self.try_place(Kind::Thruster, d, scale, None) {
                    taken.push(d);
                    placed += 1;
                }
            }
        }
    }

    /// Places a prop on a lobe tip, nudged off it when the tip lands in a
    /// crater or on a step
    fn near_tip(&mut self, kind: Kind, tip: Vec3, scale: f32) -> bool {
        for k in 0..12 {
            let dir = if k == 0 {
                tip
            } else {
                self.around(tip, 0.05 * k as f32)
            };
            if self.try_place(kind, dir, scale, None) {
                return true;
            }
        }
        false
    }

    /// Clumps of one plant kind with grass tufts scattered around them,
    /// so each clump reads as one patch of bushes, berries or mushrooms
    fn plants(&mut self, count: usize) {
        for _ in 0..count {
            let main = self.kind_of(&[Kind::Bush, Kind::Berry, Kind::Shroom]);
            let spots = self.open_spots();
            let Some(_) = spots.into_iter().take(30).find(|&d| {
                let scale = self.rng.range(0.9, 1.3);
                self.try_place(main, d, scale, None)
            }) else {
                return;
            };
            let i = self.sites.len() - 1;
            let extra = 3 + (self.rng.next_u64() % 4) as usize;
            for _ in 0..extra {
                self.grow_from(i, &[main, main, Kind::Tuft, Kind::Tuft]);
            }
        }
    }

    /// Painted resource patches full of one kind of piece, each with an
    /// extractor or a hex grid of them in the middle
    fn patches(&mut self, out: &mut Vec<(Vec3, f32)>, count: usize, grid: f32) {
        for _ in 0..count {
            // Try the most open spots until an extractor fits
            let spots = self.open_spots();
            let Some(center) = spots.into_iter().take(20).find(|&d| {
                let a = self.footprint(Kind::Extractor, PATCH_EXTRACTOR, d);
                self.fits(d, a, MAX_SLOPE_DEG)
            }) else {
                return;
            };
            // Identical extractors share one rotation so the grid lines up
            let up = self.shape.normal(center);
            let frame = Quat::from_rotation_arc(Vec3::Y, up)
                * Quat::from_rotation_y(self.rng.range(0.0, TAU));
            let rings = if self.rng.next_f32() < grid { 1 } else { 0 };
            let step = 2.0 * Kind::Extractor.footprint() * PATCH_EXTRACTOR * 1.04;
            let origin = self.shape.surface(center);
            let mut inner: f32 = 0.0;
            for (offset, _) in hex_cells(frame, rings) {
                let dir = (origin + offset * step).normalize();
                if self.try_place(Kind::Extractor, dir, PATCH_EXTRACTOR, Some(frame)) {
                    let reach = angle_between(center, dir)
                        + self.footprint(Kind::Extractor, PATCH_EXTRACTOR, dir);
                    inner = inner.max(reach);
                }
            }
            if inner == 0.0 {
                continue;
            }
            // Pieces fill a ring outside the extractors, so they are not
            // hidden under them
            let piece = Kind::random_piece(&mut self.rng, self.shape.rock_color());
            let tilt = if piece == Kind::Tile { 0.15 } else { 0.5 };
            let angle = inner + self.rng.range(0.12, 0.18);
            out.push((center, angle));
            let count = self.rng.range(40.0, 70.0) as usize;
            for _ in 0..count {
                // A power above 1 packs pieces toward the extractor
                let u = self.rng.next_f32();
                let dist = inner + (angle * 0.95 - inner) * u * u.sqrt();
                let dir = self.around(center, dist);
                if self.shape.blocked(dir)
                    || self
                        .occupied
                        .iter()
                        .any(|&(o, a)| angle_between(o, dir) < a)
                {
                    continue;
                }
                let up = self.shape.normal(dir);
                let lean = Quat::from_rotation_x(self.rng.range(-tilt, tilt))
                    * Quat::from_rotation_z(self.rng.range(-tilt, tilt));
                let rotation = Quat::from_rotation_arc(Vec3::Y, up)
                    * Quat::from_rotation_y(self.rng.range(0.0, TAU))
                    * lean;
                let scale = self.rng.range(0.12, 0.22);
                let pos = self.shape.surface(dir) - up * scale * 0.2;
                self.sites.push(Site {
                    kind: piece,
                    dir,
                    transform: Mat4::from_scale_rotation_translation(
                        Vec3::splat(scale),
                        rotation,
                        pos,
                    ),
                });
            }
            // Keep buildings off the rest of the patch
            self.occupied.push((center, angle * 0.8));
        }
    }

    /// Hubs far apart, each ringed by smaller buildings that nearly touch it
    fn clusters(&mut self, count: usize, satellites: (u32, u32)) {
        for _ in 0..count {
            let Some(center) = self.open_spots().into_iter().find(|&d| {
                let a = self.footprint(Kind::Hub, 1.15, d);
                self.fits(d, a, MAX_SLOPE_DEG)
            }) else {
                return;
            };
            // Fall back to the size that was checked when the rolled one
            // does not fit
            let scale = self.rng.range(1.0, 1.35);
            if !self.try_place(Kind::Hub, center, scale, None)
                && !self.try_place(Kind::Hub, center, 1.15, None)
            {
                continue;
            }
            let n = satellites.0
                + (self.rng.next_u64() % (satellites.1 - satellites.0 + 1) as u64) as u32;
            for _ in 0..n {
                self.grow_from(
                    self.sites.len() - 1,
                    &[Kind::Silo, Kind::Tank, Kind::Extractor, Kind::Silo],
                );
            }
        }
    }

    /// Places one building right beside site `i`. Returns whether it fit
    fn grow_from(&mut self, i: usize, kinds: &[Kind]) -> bool {
        let base_dir = self.sites[i].dir;
        let base_angle = self
            .occupied
            .iter()
            .find(|&&(d, _)| d == base_dir)
            .map_or(0.0, |&(_, a)| a);
        for _ in 0..12 {
            let kind = self.kind_of(kinds);
            let scale = match kind {
                // Solar panels keep one size so they tile
                Kind::Solar => SOLAR_SCALE,
                Kind::Bush | Kind::Berry | Kind::Shroom => self.rng.range(0.6, 1.0),
                Kind::Tuft | Kind::Sprig => self.rng.range(0.2, 0.32),
                // Mostly medium with an occasional big one, so sizes vary
                _ if self.rng.next_f32() < 0.25 => self.rng.range(0.8, 1.0),
                _ => self.rng.range(0.5, 0.7),
            };
            let own = self.footprint(kind, scale, base_dir);
            let gap = (base_angle + own) * self.rng.range(1.0, 1.15);
            let dir = self.around(base_dir, gap);
            if self.try_place(kind, dir, scale, None) {
                return true;
            }
        }
        false
    }

    /// Hexagon panels that tile edge to edge in a small honeycomb
    fn solar(&mut self, count: usize) {
        let scale = SOLAR_SCALE;
        for _ in 0..count {
            let Some(center) = self.open_spots().into_iter().find(|&d| {
                let a = self.footprint(Kind::Solar, scale, d);
                self.fits(d, a, MAX_SLOPE_DEG)
            }) else {
                return;
            };
            let up = self.shape.normal(center);
            let frame = Quat::from_rotation_arc(Vec3::Y, up)
                * Quat::from_rotation_y(self.rng.range(0.0, TAU));
            let step = 3f32.sqrt() * scale * 1.04;
            // Random jitter on the ring distance makes ragged honeycombs
            let mut cells: Vec<(Vec3, f32)> = hex_cells(frame, 2)
                .into_iter()
                .map(|(offset, dist)| (offset, dist + self.rng.range(0.0, 1.2)))
                .collect();
            cells.sort_by(|x, y| x.1.total_cmp(&y.1));
            let want = 3 + (self.rng.next_u64() % 6) as usize;
            let origin = self.shape.surface(center);
            let mut placed = 0;
            for (offset, _) in cells {
                let dir = origin + offset * step;
                if self.try_place(Kind::Solar, dir, scale, Some(frame)) {
                    placed += 1;
                }
                if placed == want {
                    break;
                }
            }
        }
    }
}

/// Places every prop and paints resource patches onto `shape`
pub fn place(shape: &mut AsteroidShape, params: &PropParams, seed: u64) -> Vec<Site> {
    let mut patches = Vec::new();
    let sites = {
        let mut placer = Placer {
            shape,
            rng: Rng::new(seed),
            occupied: Vec::new(),
            sites: Vec::new(),
        };
        let d = params.density.clamp(0.0, 1.0);
        let recipe = params.theme.recipe();
        let thrusters = placer.roll(recipe.thrusters);
        placer.heroes(&recipe, thrusters, d);
        if params.patches {
            // Dense rocks get one more patch unless the theme has none
            let bonus = recipe.patches.1 > 0 && d > 0.6;
            let n = placer.roll(recipe.patches) as usize + bonus as usize;
            placer.patches(&mut patches, n, recipe.grid);
        }
        let clusters = (recipe.hubs * (1.0 + d * 3.0)).round() as usize;
        let lo = 1 + (d * 2.0) as u32;
        placer.clusters(clusters, (lo, lo + 3));
        placer.solar((recipe.solar * (1.0 + d * 2.0)).round() as usize);
        let plants = placer.roll(recipe.plants) as f32 * (0.5 + d);
        placer.plants(plants.round() as usize);

        // Grow more off the existing props so they stay clustered
        let extra = (recipe.grow * d * d * 60.0) as usize;
        let mut tries = 0;
        let mut grown = 0;
        while grown < extra && tries < extra * 6 {
            tries += 1;
            let buildings: Vec<usize> = (0..placer.sites.len())
                .filter(|&i| !placer.sites[i].kind.is_piece())
                .collect();
            if buildings.is_empty() {
                break;
            }
            let i = buildings[(placer.rng.next_u64() % buildings.len() as u64) as usize];
            if placer.grow_from(i, recipe.grow_kinds) {
                grown += 1;
            }
        }
        (placer.sites, placer.occupied)
    };
    let (mut sites, occupied) = sites;
    for (dir, angle) in patches {
        shape.add_patch(dir, angle);
    }

    // Buildings darken the rock around their base and hubs level the
    // ground under them. That moves the surface, so every prop is moved
    // along its direction to stay on it
    let before: Vec<f32> = sites.iter().map(|s| shape.radius(s.dir)).collect();
    let pads: Vec<(Vec3, f32, bool)> = sites
        .iter()
        .filter(|s| s.kind.piped())
        .filter_map(|s| {
            let angle = occupied.iter().find(|o| o.0 == s.dir)?.1;
            Some((s.dir, angle, s.kind == Kind::Hub))
        })
        .collect();
    shape.add_pads(&pads);
    for (site, old) in sites.iter_mut().zip(before) {
        let shift = site.dir * (shape.radius(site.dir) - old);
        site.transform = Mat4::from_translation(shift) * site.transform;
    }
    sites
}

/// Pipes that hug the ground and join every piped building in a tree,
/// built as one mesh in world space. Pipes to docks and thrusters run in
/// parallel bundles of three
pub fn pipes(shape: &AsteroidShape, sites: &[Site], color: Vec3, collar: Vec3) -> Mesh {
    let nodes: Vec<(Vec3, Kind)> = sites
        .iter()
        .filter(|s| s.kind.piped())
        .map(|s| (s.dir, s.kind))
        .collect();
    let mut mesh = Mesh::default();
    if nodes.len() < 2 {
        return mesh;
    }

    // Kruskal's algorithm on angular distance over the pipes that can be
    // built gives a minimum spanning forest. Long pipes and ones that would
    // cross a crater are never candidates, so skipping them cannot split
    // a group that another pipe could still join
    let mut edges: Vec<(f32, usize, usize)> = Vec::new();
    for i in 0..nodes.len() {
        for j in i + 1..nodes.len() {
            let d = angle_between(nodes[i].0, nodes[j].0);
            let limit = if nodes[i].1 == Kind::Hub && nodes[j].1 == Kind::Hub {
                HUB_PIPE_ANGLE
            } else {
                MAX_PIPE_ANGLE
            };
            if d <= limit {
                edges.push((d, i, j));
            }
        }
    }
    edges.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut group: Vec<usize> = (0..nodes.len()).collect();
    let big = |k: Kind| matches!(k, Kind::Dock | Kind::Thruster);
    for (_, i, j) in edges {
        let (gi, gj) = (root(&mut group, i), root(&mut group, j));
        if gi == gj {
            continue;
        }
        let path = ground_path(shape, nodes[i].0, nodes[j].0, 0.0);
        if path.iter().any(|&(d, _)| shape.blocked(d)) {
            continue;
        }
        group[gi] = gj;
        tube(&mut mesh, &path, color, collar);
        if big(nodes[i].1) || big(nodes[j].1) {
            for side in [-2.5, 2.5] {
                let path = ground_path(shape, nodes[i].0, nodes[j].0, side * PIPE_RADIUS);
                if !path.iter().any(|&(d, _)| shape.blocked(d)) {
                    tube(&mut mesh, &path, color, collar);
                }
            }
        }
    }
    mesh
}

/// One pipe along `path`, with collars and small white and pink fairy
/// lights between them, like reference 34
fn tube(mesh: &mut Mesh, path: &[(Vec3, Vec3)], color: Vec3, collar: Vec3) {
    let points: Vec<Vec3> = path.iter().map(|p| p.1).collect();
    let dirs: Vec<Vec3> = path.iter().map(|p| p.0).collect();
    sweep(
        mesh,
        &points,
        &vec![PIPE_RADIUS; points.len()],
        &dirs,
        color,
        0.0,
    );

    let collar_mesh = capsule_disc(
        PIPE_RADIUS * 1.6,
        -PIPE_RADIUS,
        PIPE_RADIUS,
        PIPE_RADIUS * 0.6,
        collar,
        0.0,
    );
    let lights = [
        ball(PIPE_RADIUS * 0.4, 0.0, Vec3::ONE, PIPE_LIGHT_GLOW),
        ball(
            PIPE_RADIUS * 0.4,
            0.0,
            Vec3::new(1.0, 0.6, 0.8),
            PIPE_LIGHT_GLOW,
        ),
    ];
    // Collars and lights take turns every 6 path steps
    for (n, k) in (6..path.len()).step_by(6).enumerate() {
        if k + 6 >= path.len() {
            break;
        }
        let (dir, p) = path[k];
        if n % 2 == 0 {
            let tangent = (path[k + 1].1 - path[k - 1].1).normalize();
            let m = Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, tangent), p);
            mesh.append(&collar_mesh, m);
        } else {
            let m = Mat4::from_translation(p + dir * PIPE_RADIUS);
            mesh.append(&lights[(n / 2) % 2], m);
        }
    }
}

/// Points along the great circle from `a` to `b`, lifted to sit on the
/// ground. `offset` shifts the path sideways by that world distance, for
/// parallel pipes. Each entry is the direction and the world position
fn ground_path(shape: &AsteroidShape, a: Vec3, b: Vec3, offset: f32) -> Vec<(Vec3, Vec3)> {
    let theta = angle_between(a, b);
    let steps = ((theta * 4.0 / 0.05) as usize).max(4);
    let side = a.cross(b).normalize_or_zero();
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let dir = slerp(a, b, theta, t);
            let dir = (dir + side * offset / shape.radius(dir)).normalize();
            let up = shape.normal(dir);
            (dir, shape.surface(dir) + up * PIPE_RADIUS * 0.5)
        })
        .collect()
}

/// The group that node `i` belongs to, for union find
fn root(group: &mut [usize], i: usize) -> usize {
    let mut i = i;
    while group[i] != i {
        group[i] = group[group[i]];
        i = group[i];
    }
    i
}

fn angle_between(a: Vec3, b: Vec3) -> f32 {
    a.normalize().dot(b.normalize()).clamp(-1.0, 1.0).acos()
}

fn slerp(a: Vec3, b: Vec3, theta: f32, t: f32) -> Vec3 {
    if theta < 1e-4 {
        return a;
    }
    ((a * ((1.0 - t) * theta).sin() + b * (t * theta).sin()) / theta.sin()).normalize()
}

/// Offsets of a hex grid out to `rings` rings, in units of the spacing
/// between neighbors, in the tangent plane of `frame`, with each cell's
/// ring distance, nearest first. Neighbors of a hexagon with a corner on
/// +x lie across its flat sides, at 30 degrees plus multiples of 60
fn hex_cells(frame: Quat, rings: i32) -> Vec<(Vec3, f32)> {
    let a = frame * Vec3::new(30f32.to_radians().cos(), 0.0, -30f32.to_radians().sin());
    let b = frame * Vec3::new(90f32.to_radians().cos(), 0.0, -90f32.to_radians().sin());
    let mut cells = Vec::new();
    for q in -rings..=rings {
        for r in -rings..=rings {
            let dist = ((q * q + r * r + q * r) as f32).sqrt();
            if dist <= rings as f32 {
                cells.push((a * q as f32 + b * r as f32, dist));
            }
        }
    }
    cells.sort_by(|x, y| x.1.total_cmp(&y.1));
    cells
}

/// Evenly spread directions on the unit sphere
fn fibonacci(count: usize) -> Vec<Vec3> {
    let golden = std::f32::consts::PI * (3.0 - 5f32.sqrt());
    (0..count)
        .map(|i| {
            let y = 1.0 - 2.0 * (i as f32 + 0.5) / count as f32;
            let ring = (1.0 - y * y).sqrt();
            let a = golden * i as f32;
            Vec3::new(ring * a.cos(), y, ring * a.sin())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::procgen::asteroid::AsteroidParams;

    fn placed(seed: u64) -> (AsteroidShape, Vec<Site>) {
        let mut shape = AsteroidShape::new(
            seed,
            &AsteroidParams::random(seed, Theme::random(seed)),
            Theme::random(seed),
        );
        let sites = place(&mut shape, &PropParams::default(), seed);
        (shape, sites)
    }

    #[test]
    fn buildings_sit_on_the_surface() {
        for seed in 0..10 {
            let (shape, sites) = placed(seed);
            assert!(sites.iter().any(|s| s.kind == Kind::Hub));
            for s in sites.iter().filter(|s| !s.kind.is_piece()) {
                let origin = s.transform.transform_point3(Vec3::ZERO);
                assert!((origin.length() - shape.radius(origin)).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn footprints_do_not_overlap() {
        for seed in 0..10 {
            let (shape, sites) = placed(seed);
            let b: Vec<&Site> = sites.iter().filter(|s| !s.kind.is_piece()).collect();
            for i in 0..b.len() {
                for j in i + 1..b.len() {
                    let fi = b[i].kind.footprint() * b[i].transform.x_axis.length()
                        / shape.radius(b[i].dir);
                    let fj = b[j].kind.footprint() * b[j].transform.x_axis.length()
                        / shape.radius(b[j].dir);
                    assert!(angle_between(b[i].dir, b[j].dir) >= (fi + fj) * 0.94);
                }
            }
        }
    }

    #[test]
    fn themes_change_the_mix() {
        let count = |theme: Theme, kind: Kind| {
            (0..10)
                .map(|seed| {
                    let mut shape = AsteroidShape::new(
                        seed,
                        &AsteroidParams::random(seed, Theme::random(seed)),
                        Theme::random(seed),
                    );
                    let params = PropParams {
                        theme,
                        ..PropParams::default()
                    };
                    place(&mut shape, &params, seed)
                        .iter()
                        .filter(|s| s.kind == kind)
                        .count()
                })
                .sum::<usize>()
        };
        assert!(count(Theme::Nature, Kind::Bush) > 20);
        assert_eq!(count(Theme::Outpost, Kind::Bush), 0);
        let pieces = |theme: Theme| Kind::PIECES.iter().map(|&k| count(theme, k)).sum::<usize>();
        assert!(pieces(Theme::Mining) > 2 * pieces(Theme::Outpost));
        assert_eq!(count(Theme::Bare, Kind::Hub), 0);
        assert_eq!(pieces(Theme::Bare), 0);
    }

    #[test]
    fn nothing_sits_on_lava() {
        let mut lava_seeds = 0;
        for seed in 0..60 {
            let mut params = AsteroidParams::random(seed, Theme::random(seed));
            if params.crust == 0.0 {
                continue;
            }
            params.lava = true;
            lava_seeds += 1;
            let mut shape = AsteroidShape::new(seed, &params, Theme::random(seed));
            let sites = place(&mut shape, &PropParams::default(), seed);
            // Crater props skip the ground check on purpose
            assert!(
                sites
                    .iter()
                    .all(|s| shape.in_crater(s.dir) || !shape.blocked(s.dir))
            );
        }
        assert!(lava_seeds > 0);
    }

    #[test]
    fn each_patch_has_one_piece_type() {
        for seed in 0..10 {
            let mut shape = AsteroidShape::new(
                seed,
                &AsteroidParams::random(seed, Theme::random(seed)),
                Theme::random(seed),
            );
            let params = PropParams {
                theme: Theme::Mining,
                ..PropParams::default()
            };
            let sites = place(&mut shape, &params, seed);
            let pieces: Vec<&Site> = sites.iter().filter(|s| s.kind.is_piece()).collect();
            assert!(!pieces.is_empty());
            // Patches never overlap, so close pieces share a patch
            for a in &pieces {
                for b in &pieces {
                    if angle_between(a.dir, b.dir) < 0.1 {
                        assert_eq!(a.kind, b.kind);
                    }
                }
            }
        }
    }

    #[test]
    fn pipe_faces_point_outward() {
        let (shape, sites) = placed(4);
        let mesh = pipes(&shape, &sites, Vec3::ONE, Vec3::ONE);
        assert!(!mesh.indices.is_empty());
        let ok = mesh.indices.chunks_exact(3).all(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| i as usize);
            let face = (mesh.positions[b] - mesh.positions[a])
                .cross(mesh.positions[c] - mesh.positions[a]);
            face.length() < 1e-9 || face.dot(mesh.normals[a]) > 0.0
        });
        assert!(ok);
    }
}
