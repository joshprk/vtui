use core::{
    hash::{BuildHasherDefault, Hash, Hasher},
    panic::Location,
};
use std::collections::HashMap;

use rustc_hash::FxHasher;

use crate::element::Element;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Identity(u64);

impl Identity {
    pub(crate) fn root() -> Self {
        let hasher = FxHasher::default();
        Self(hasher.finish())
    }

    #[track_caller]
    pub(crate) fn element<T: Element>(parent: Identity) -> Self {
        let mut hasher = FxHasher::default();
        let location = Location::caller();
        let element_id = typeid::of::<T>();

        location.hash(&mut hasher);
        element_id.hash(&mut hasher);
        parent.hash(&mut hasher);

        Self(hasher.finish())
    }

    pub(crate) fn keyed<T: Element>(key: impl Hash, parent: Identity) -> Self {
        let mut hasher = FxHasher::default();

        let element_id = typeid::of::<T>();
        element_id.hash(&mut hasher);

        key.hash(&mut hasher);
        parent.hash(&mut hasher);

        Self(hasher.finish())
    }
}

pub(crate) type IdentityMap<V> = HashMap<Identity, V, BuildHasherDefault<IdentityHasher>>;

#[derive(Default)]
pub(crate) struct IdentityHasher(u64);

impl Hasher for IdentityHasher {
    fn write_u64(&mut self, value: u64) {
        self.0 = value;
    }

    fn write(&mut self, _: &[u8]) {
        panic!("IdentityHasher only accepts a u64");
    }

    fn finish(&self) -> u64 {
        self.0
    }
}
