//! Native shim regression tests and opt-in cooking benchmark.
use super::*;
use std::sync::Arc;
use std::time::Instant;

fn tetrahedron(scale: Real) -> Vec<Real> {
    vec![
        0.0, 0.0, 0.0, scale, 0.0, 0.0, 0.0, scale, 0.0, 0.0, 0.0, scale,
    ]
}

fn add_hull(world: &mut World, points: &[Real], x: Real, sensor: bool) -> (u64, u64) {
    unsafe {
        let body = fsr_body_create(world, BODY_KIND_FIXED, x, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0);
        let collider = fsr_collider_convex_hull(
            world,
            body,
            points.as_ptr(),
            points.len() / 3,
            0.5,
            0.0,
            1.0,
            u8::from(sensor),
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
        );
        (body, collider)
    }
}

fn collider(world: &World, raw: u64) -> &Collider {
    world.collider_set.get(collider_from_raw(raw)).unwrap()
}

fn shape_address(world: &World, raw: u64) -> *const () {
    collider(world, raw).shape() as *const _ as *const ()
}

#[test]
fn same_points_share_one_shape_but_not_collider_state() {
    let mut world = World::default();
    let points = tetrahedron(1.0);
    let (body_a, a) = add_hull(&mut world, &points, 0.0, false);
    let (_, b) = add_hull(&mut world, &points, 4.0, true);
    let (_, c) = add_hull(&mut world, &tetrahedron(2.0), 8.0, false);
    assert_ne!(a, b);
    assert_eq!(shape_address(&world, a), shape_address(&world, b));
    assert_ne!(shape_address(&world, a), shape_address(&world, c));
    assert!(!collider(&world, a).is_sensor());
    assert!(collider(&world, b).is_sensor());
    assert_eq!(world.convex_hulls.cooks, 2);

    let mut other = World::default();
    let (_, d) = add_hull(&mut other, &points, 0.0, false);
    assert_ne!(shape_address(&world, a), shape_address(&other, d));
    assert_eq!(other.convex_hulls.cooks, 1);

    unsafe { fsr_body_destroy(&mut world, body_a) };
    assert!(world.collider_set.get(collider_from_raw(a)).is_none());
    let (_, e) = add_hull(&mut world, &points, 12.0, false);
    assert_eq!(shape_address(&world, b), shape_address(&world, e));
    assert_eq!(world.convex_hulls.cooks, 2);
    unsafe { fsr_collider_destroy(&mut world, e) };
    assert!(world.collider_set.get(collider_from_raw(b)).is_some());
}

#[test]
fn eviction_does_not_invalidate_live_colliders() {
    let mut world = World::default();
    let points = tetrahedron(1.0);
    let (_, a) = add_hull(&mut world, &points, 0.0, false);
    for i in 1..=convex_hull_cache::MAX_ENTRIES {
        let (body, _) = add_hull(&mut world, &tetrahedron(1.0 + i as Real), 4.0, false);
        unsafe { fsr_body_destroy(&mut world, body) };
    }
    let (_, b) = add_hull(&mut world, &points, 8.0, false);
    assert_eq!(world.convex_hulls.cooks, convex_hull_cache::MAX_ENTRIES + 2);
    // The old shape is still alive, but was evicted and had to be cooked again.
    assert_ne!(shape_address(&world, a), shape_address(&world, b));
    assert!(collider(&world, a).shape().as_convex_polyhedron().is_some());
}

#[test]
fn world_destruction_releases_the_last_shared_shape_reference() {
    unsafe {
        let world = fsr_world_new();
        let (body, raw) = add_hull(&mut *world, &tetrahedron(1.0), 0.0, false);
        let weak = Arc::downgrade(&collider(&*world, raw).shared_shape().0);

        fsr_body_destroy(world, body);
        assert!(weak.upgrade().is_some());
        fsr_world_destroy(world);
        assert!(weak.upgrade().is_none());
    }
}

#[test]
fn cache_point_limit_is_inclusive_and_oversized_hulls_still_cook() {
    let mut world = World::default();
    let mut points = tetrahedron(1.0);
    points.resize(512 * 3, 0.0);
    let (_, a) = add_hull(&mut world, &points, 0.0, false);
    let (_, b) = add_hull(&mut world, &points, 4.0, false);
    assert_eq!(shape_address(&world, a), shape_address(&world, b));
    assert_eq!(world.convex_hulls.cooks, 1);

    points.extend_from_slice(&[0.0; 3]);
    let (_, c) = add_hull(&mut world, &points, 8.0, false);
    let (_, d) = add_hull(&mut world, &points, 12.0, false);
    assert_ne!(shape_address(&world, c), shape_address(&world, d));
    assert_eq!(world.convex_hulls.cooks, 3);
}

#[test]
fn byte_budget_evicts_before_entry_limit_and_preserves_live_shapes() {
    use convex_hull_cache::{MAX_ENTRIES, MAX_ESTIMATED_BYTES};

    let mut world = World::default();
    let points = fixture(512);
    let (_, first) = add_hull(&mut world, &points, 0.0, false);
    let first_address = shape_address(&world, first);
    for i in 1..MAX_ENTRIES {
        let scale = 1.0 + i as Real * 0.01;
        let input: Vec<Real> = points.iter().map(|v| v * scale).collect();
        let (body, raw) = add_hull(&mut world, &input, 4.0, false);
        assert_ne!(raw, u64::MAX);
        unsafe { fsr_body_destroy(&mut world, body) };
        assert!(world.convex_hulls.estimated_bytes <= MAX_ESTIMATED_BYTES);
    }
    assert!(world.convex_hulls.evictions > 0);
    let (_, recreated) = add_hull(&mut world, &points, 8.0, false);
    assert_ne!(first_address, shape_address(&world, recreated));
    assert_eq!(first_address, shape_address(&world, first));
    world.convex_hulls.clear();
    assert_eq!(world.convex_hulls.estimated_bytes, 0);
    assert_eq!(first_address, shape_address(&world, first));
}

#[test]
fn cache_key_compares_full_float_bits() {
    let mut world = World::default();
    let points = tetrahedron(1.0);
    let mut different = points.clone();
    different[0] = -0.0;
    let (_, a) = add_hull(&mut world, &points, 0.0, false);
    let (_, b) = add_hull(&mut world, &different, 4.0, false);
    let (_, c) = add_hull(&mut world, &points, 8.0, false);
    assert_ne!(shape_address(&world, a), shape_address(&world, b));
    assert_eq!(shape_address(&world, a), shape_address(&world, c));
    assert_eq!(world.convex_hulls.cooks, 2);
}

#[test]
fn rejected_hulls_are_not_cached() {
    let mut world = World::default();
    let invalid = [0.0; 12];
    let (_, a) = add_hull(&mut world, &invalid, 0.0, false);
    let (_, b) = add_hull(&mut world, &invalid, 4.0, false);
    assert_eq!(a, u64::MAX);
    assert_eq!(b, u64::MAX);
    assert_eq!(world.convex_hulls.cooks, 2);
    let (_, c) = add_hull(&mut world, &tetrahedron(1.0), 8.0, false);
    assert_ne!(c, u64::MAX);
}

#[test]
fn successful_restore_discards_transient_cache() {
    let mut world = World::default();
    let points = tetrahedron(1.0);
    let (_, a) = add_hull(&mut world, &points, 0.0, false);
    unsafe {
        let mut len = 0;
        let bytes = fsr_world_snapshot(&mut world, &mut len);
        assert!(!bytes.is_null());
        let restored = fsr_world_restore(&mut world, bytes, len);
        fsr_world_snapshot_free(bytes, len);
        assert_eq!(restored, 1);
    }
    assert!(world.collider_set.get(collider_from_raw(a)).is_some());
    let (_, b) = add_hull(&mut world, &points, 4.0, false);
    let (_, c) = add_hull(&mut world, &points, 8.0, false);
    assert_eq!(world.convex_hulls.cooks, 2);
    assert_eq!(shape_address(&world, b), shape_address(&world, c));
}

// Generic synthetic hulls: 14 vertices (cube plus axial tips) or 100
// approximately uniformly spaced points on a sphere. No external assets.
fn fixture(vertices: usize) -> Vec<Real> {
    if vertices == 14 {
        let mut points = Vec::new();
        for x in [-1.0, 1.0] {
            for y in [-1.0, 1.0] {
                for z in [-1.0, 1.0] {
                    points.extend_from_slice(&[x, y, z]);
                }
            }
        }
        for axis in 0..3 {
            for sign in [-1.25, 1.25] {
                let mut point = [0.0; 3];
                point[axis] = sign;
                points.extend_from_slice(&point);
            }
        }
        return points;
    }
    let mut points = Vec::new();
    for i in 0..vertices {
        let z = 1.0 - 2.0 * (i as Real + 0.5) / vertices as Real;
        let r = (1.0 - z * z).sqrt();
        let angle = i as Real * 2.399_963_1;
        points.extend_from_slice(&[r * angle.cos(), r * angle.sin(), z]);
    }
    points
}

fn matches_env(name: &str, value: &str) -> bool {
    std::env::var(name).map_or(true, |selected| selected == value)
}

/// Run with cargo test --locked --release hull_cache_benchmark -- --ignored --nocapture.
/// Optional filters: FSR_HULL_BENCH_MODE=uncached|cached,
/// FSR_HULL_BENCH_VERTICES=14|100|512, FSR_HULL_BENCH_COUNT=1|50|150|500|1000,
/// FSR_HULL_BENCH_LAYOUT=repeat|unique|mixed. Each row is one sample.
/// For process CPU/peak RSS, run the compiled test binary directly under
/// the platform's time utility with one mode/fixture/count/layout selected.
#[test]
#[ignore = "opt-in performance benchmark; not a timing assertion"]
fn hull_cache_benchmark() {
    println!(
        "mode,vertices,count,layout,sample,cold_us,cold_cooks,remove_us,warm_us,warm_cooks,drop_us,cold_evictions,cold_bytes,warm_evictions,warm_bytes"
    );
    for bypass in [true, false] {
        let mode = if bypass { "uncached" } else { "cached" };
        if !matches_env("FSR_HULL_BENCH_MODE", mode) {
            continue;
        }
        for vertices in [14, 100, 512] {
            if !matches_env("FSR_HULL_BENCH_VERTICES", &vertices.to_string()) {
                continue;
            }
            let points = fixture(vertices);
            for count in [1, 50, 150, 500, 1000] {
                if !matches_env("FSR_HULL_BENCH_COUNT", &count.to_string()) {
                    continue;
                }
                for layout in ["repeat", "unique", "mixed"] {
                    if !matches_env("FSR_HULL_BENCH_LAYOUT", layout) {
                        continue;
                    }
                    let inputs: Vec<Vec<Real>> = (0..count)
                        .map(|i| {
                            let scale = if layout == "unique" || (layout == "mixed" && i % 2 == 1) {
                                1.0 + (i + 1) as Real * 0.001
                            } else {
                                1.0
                            };
                            points.iter().map(|v| v * scale).collect()
                        })
                        .collect();
                    for sample in 0..7 {
                        let start = Instant::now();
                        let mut world = Box::new(World::default());
                        world.convex_hulls.bypass = bypass;
                        let mut bodies = Vec::with_capacity(count);
                        for (i, input) in inputs.iter().enumerate() {
                            let (body, raw) = add_hull(&mut world, input, i as Real * 4.0, false);
                            assert_ne!(raw, u64::MAX);
                            bodies.push(body);
                        }
                        let cold_us = start.elapsed().as_micros();
                        let cold_cooks = world.convex_hulls.cooks;
                        let cold_evictions = world.convex_hulls.evictions;
                        let cold_bytes = world.convex_hulls.estimated_bytes;

                        let start = Instant::now();
                        for body in bodies.drain(..) {
                            unsafe { fsr_body_destroy(&mut *world, body) };
                        }
                        let remove_us = start.elapsed().as_micros();

                        let start = Instant::now();
                        for (i, input) in inputs.iter().enumerate() {
                            let (_, raw) = add_hull(&mut world, input, i as Real * 4.0, false);
                            assert_ne!(raw, u64::MAX);
                        }
                        let warm_us = start.elapsed().as_micros();
                        let warm_cooks = world.convex_hulls.cooks - cold_cooks;
                        if bypass {
                            assert_eq!(cold_cooks, count);
                            assert_eq!(warm_cooks, count);
                        } else if layout == "repeat" {
                            assert_eq!(cold_cooks, 1);
                            assert_eq!(warm_cooks, 0);
                        }

                        let warm_evictions = world.convex_hulls.evictions - cold_evictions;
                        let warm_bytes = world.convex_hulls.estimated_bytes;
                        assert!(cold_bytes <= convex_hull_cache::MAX_ESTIMATED_BYTES);
                        assert!(warm_bytes <= convex_hull_cache::MAX_ESTIMATED_BYTES);
                        let start = Instant::now();
                        drop(world);
                        let drop_us = start.elapsed().as_micros();
                        println!("{mode},{vertices},{count},{layout},{sample},{cold_us},{cold_cooks},{remove_us},{warm_us},{warm_cooks},{drop_us},{cold_evictions},{cold_bytes},{warm_evictions},{warm_bytes}");
                    }
                }
            }
        }
    }
}
