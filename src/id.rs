use std::{
    any::type_name,
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    panic::Location,
};

/// Identifies an instance across passes, independently of its props.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ComponentId(u64);

fn hash(value: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

#[derive(Hash)]
pub(crate) struct Key(u64);

impl Key {
    pub(crate) fn new(value: impl Eq + Hash) -> Self {
        Self(hash(value))
    }
}

/// Reuses the same occurrence table for each traversal of the component tree.
#[derive(Default)]
pub(crate) struct ComponentIds(HashMap<u64, usize>);

impl ComponentIds {
    pub(crate) fn begin_pass(&mut self) -> ComponentId {
        self.0.clear();
        ComponentId(0)
    }

    #[track_caller]
    pub(crate) fn child<E>(&mut self, parent: ComponentId, key: Option<Key>) -> ComponentId {
        let scope = hash((parent, Location::caller()));
        let index = self.0.entry(scope).or_default();
        let id = ComponentId(hash((scope, *index, type_name::<E>(), key)));
        *index += 1;
        id
    }
}
