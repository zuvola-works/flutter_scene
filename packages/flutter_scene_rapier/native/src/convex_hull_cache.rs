//! World-local cache of immutable cooked convex hulls.
use rapier3d::prelude::*;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

// Initial experimental limits. Oversized hulls still cook normally.
// FIFO bounds both retained shape count and input-key storage.
pub(crate) const MAX_ENTRIES: usize = 128;
const MAX_POINTS: usize = 512;

#[derive(Default)]
pub(crate) struct ConvexHullCache {
    shapes: HashMap<Arc<[u32]>, SharedShape>,
    fifo: VecDeque<Arc<[u32]>>,
    // Test-only bypass and counter let the same FFI path be benchmarked
    // without changing the production ABI or adding per-collider logging.
    #[cfg(test)]
    pub(crate) bypass: bool,
    #[cfg(test)]
    pub(crate) cooks: usize,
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

        // Compare the full ordered f32 bit sequence, not just its hash.
        // Distinct inputs (including differently ordered points) cannot
        // accidentally alias. No geometry or material is stored in Dart.
        let key: Vec<u32> = packed.iter().map(|v| v.to_bits()).collect();
        if let Some(shape) = self.shapes.get(key.as_slice()) {
            return Some(shape.clone());
        }

        let shape = self.cook(packed)?;
        if self.shapes.len() == MAX_ENTRIES {
            if let Some(oldest) = self.fifo.pop_front() {
                self.shapes.remove(oldest.as_ref());
            }
        }
        let key: Arc<[u32]> = key.into();
        self.fifo.push_back(key.clone());
        self.shapes.insert(key, shape.clone());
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
    }
}
