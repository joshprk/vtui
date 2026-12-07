use core::{
    hash::{Hash, Hasher},
    panic::Location,
};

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
