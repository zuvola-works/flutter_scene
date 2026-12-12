//! World-local cache of immutable cooked convex hulls.
use rapier3d::prelude::*;
use std::collections::{HashMap, VecDeque};
use std::mem::size_of_val;
use std::sync::Arc;

pub(crate) const MAX_ENTRIES: usize = 128;
const MAX_POINTS: usize = 512;
// Budget for estimated key and cooked hull payloads owned by the cache,
// not a cap on allocator capacity, all live colliders or process RSS.
pub(crate) const MAX_ESTIMATED_BYTES: usize = 4 * 1024 * 1024;

struct Entry {
    shape: SharedShape,
    estimated_bytes: usize,
}

#[derive(Default)]
pub(crate) struct ConvexHullCache {
    shapes: HashMap<Arc<[u8]>, Entry>,
    fifo: VecDeque<Arc<[u8]>>,
    pub(crate) estimated_bytes: usize,
    // Test-only bypass and counters let the same FFI path be benchmarked
    // without changing the production ABI or adding per-collider logging.
    #[cfg(test)]
    pub(crate) bypass: bool,
    #[cfg(test)]
    pub(crate) cooks: usize,
    #[cfg(test)]
    pub(crate) evictions: usize,
}

impl ConvexHullCache {
    pub(crate) fn get_or_cook(&mut self, packed: &[Real]) -> Option<SharedShape> {
        #[cfg(test)]
        if self.bypass {
            return self.cook(packed);
        }
        if packed.len() / 3 > MAX_POINTS {
            return self.cook(packed);
        }

        // SAFETY: Real is f32 in this shim. The initialized float slice
        // has no padding, u8 has alignment 1 and every byte is valid.
        // The byte view borrows the input for the duration of this call.
        // Native byte order is sufficient for this transient world-local
        // key. Exact bit comparison also resolves hash collisions.
        let key = unsafe {
            std::slice::from_raw_parts(packed.as_ptr().cast::<u8>(), size_of_val(packed))
        };
        if let Some(entry) = self.shapes.get(key) {
            return Some(entry.shape.clone());
        }

        let shape = self.cook(packed)?;
        let Some(bytes) = estimated_payload_bytes(key.len(), &shape) else {
            return Some(shape);
        };
        if bytes > MAX_ESTIMATED_BYTES {
            return Some(shape);
        }
        while self.shapes.len() >= MAX_ENTRIES || self.estimated_bytes + bytes > MAX_ESTIMATED_BYTES
        {
            let oldest = self.fifo.pop_front().expect("cache FIFO is not empty");
            let entry = self
                .shapes
                .remove(oldest.as_ref())
                .expect("cache entry exists");
            self.estimated_bytes -= entry.estimated_bytes;
            #[cfg(test)]
            {
                self.evictions += 1;
            }
        }

        // Own the key only on a successful, cacheable miss.
        let key: Arc<[u8]> = Arc::from(key);
        self.fifo.push_back(key.clone());
        self.shapes.insert(
            key,
            Entry {
                shape: shape.clone(),
                estimated_bytes: bytes,
            },
        );
        self.estimated_bytes += bytes;
        Some(shape)
    }

    fn cook(&mut self, packed: &[Real]) -> Option<SharedShape> {
        if packed.iter().any(|v| !v.is_finite()) {
            return None;
        }
        let points: Vec<Vector> = packed
            .chunks_exact(3)
            .map(|p| Vector::new(p[0], p[1], p[2]))
            .collect();
        #[cfg(test)]
        {
            self.cooks += 1;
        }
        SharedShape::convex_hull(&points)
    }

    pub(crate) fn clear(&mut self) {
        self.shapes.clear();
        self.fifo.clear();
        self.estimated_bytes = 0;
    }
}

fn estimated_payload_bytes(key_bytes: usize, shape: &SharedShape) -> Option<usize> {
    let hull = shape.as_convex_polyhedron()?;
    // Parry exposes the populated slices, not their capacities. Estimate
    // the unexposed vertex-to-edge adjacency using the vertex-to-face
    // count (equal for a closed convex polyhedron). Allocator, Arc and
    // hash-table overhead are excluded; this is deliberately an estimate.
    Some(
        key_bytes
            + size_of_val(hull)
            + size_of_val(hull.points())
            + size_of_val(hull.vertices())
            + size_of_val(hull.faces())
            + size_of_val(hull.edges())
            + size_of_val(hull.vertices_adj_to_face())
            + size_of_val(hull.edges_adj_to_face())
            + 2 * size_of_val(hull.faces_adj_to_vertex()),
    )
}
