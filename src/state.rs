use core::{
    any::{Any, TypeId},
    hash::{BuildHasherDefault, Hash, Hasher},
    marker::PhantomData,
    ops::Deref,
    panic::Location,
};
use std::collections::HashMap;

use generational_box::{GenerationalBox, Owner, UnsyncStorage};
use rustc_hash::FxHasher;

/// A handle to state owned by a component. It is `Copy`, so move it into as
/// many closures as needed.
///
/// The lifetime ties the handle to the pass it was created in. A child's
/// handle therefore cannot be stored in a parent, sent over the event bus, or
/// kept after the child runs. State flows down as values and back up as
/// callbacks.
///
/// ```
/// # use vtui::prelude::*;
/// fn handle_keeps_its_pass_lifetime<'a>(c: Component<'a>) {
///     let _: State<'a, i32> = c.state(|| 0);
/// }
/// ```
///
/// ```compile_fail
/// # use vtui::prelude::*;
/// fn needs_static<T: 'static>(_: T) {}
///
/// fn handle_is_not_static(c: Component) {
///     needs_static(c.state(|| 0));
/// }
/// ```
pub struct State<'a, T: 'static> {
    inner: GenerationalBox<T>,
    brand: PhantomData<&'a ()>,
}

impl<T: 'static> State<'_, T> {
    pub fn read(&self) -> impl Deref<Target = T> + use<T> {
        self.inner.read()
    }

    pub fn set(&self, update: impl FnOnce(&mut T)) {
        update(&mut self.inner.write());
    }
}

impl<T: 'static> Clone for State<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for State<'_, T> {}

/// Identifies one `state` call: the call site and the type of the value. It is
/// computed from constants, so in release builds it is usually a constant too.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct StateIdentity(u64);

impl StateIdentity {
    #[inline(always)]
    pub(crate) fn new<T: 'static>(site: &'static Location<'static>) -> Self {
        let mut hasher = FxHasher::default();

        site.hash(&mut hasher);
        TypeId::of::<T>().hash(&mut hasher);

        Self(hasher.finish())
    }
}

type StateMap<V> = HashMap<StateIdentity, V, BuildHasherDefault<StateHasher>>;

#[derive(Default)]
struct StateHasher(u64);

impl Hasher for StateHasher {
    fn write_u64(&mut self, value: u64) {
        self.0 = value;
    }

    fn write(&mut self, _: &[u8]) {
        panic!("StateHasher only accepts a u64");
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

/// All the state of one component, one value per call site and type. Dropping
/// it drops its `Owner`, which frees every value and makes outstanding handles
/// stale.
#[derive(Default)]
pub(crate) struct StateOwner {
    owner: Owner<UnsyncStorage>,
    slots: StateMap<Box<dyn Any>>,
}

impl StateOwner {
    /// Returns the state in `slot`, running `init` to create it on first use.
    pub(crate) fn state<'a, T: 'static>(
        &mut self,
        slot: StateIdentity,
        init: impl FnOnce() -> T,
    ) -> State<'a, T> {
        let inner = self
            .slots
            .entry(slot)
            .or_insert_with(|| Box::new(self.owner.insert(init())))
            .downcast_ref::<GenerationalBox<T>>()
            .copied()
            .expect("two state calls collided on one 64-bit identity");

        State {
            inner,
            brand: PhantomData,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use crate::{
        events::MouseDown,
        prelude::*,
        runtime::Runtime,
        tests::{TestDriver, click},
    };

    #[component]
    fn Counter(c: Component, seen: Rc<Cell<i32>>) {
        let count = c.state(|| 0);
        seen.set(*count.read());
        c.listen::<MouseDown>(move |_| count.set(|n| *n += 1));
    }

    #[component]
    fn Toggle(c: Component, show: Rc<Cell<bool>>, seen: Rc<Cell<i32>>) {
        c.compose(move |ui| {
            if show.get() {
                ui.element(Counter { seen });
            }
        });
    }

    #[component]
    fn Lazy(c: Component, inits: Rc<Cell<u32>>) {
        c.state(|| {
            inits.set(inits.get() + 1);
            0
        });
    }

    fn make<'a, T: Default + 'static>(c: &Component<'a>) -> State<'a, T> {
        c.state(T::default)
    }

    #[component]
    fn Helper(c: Component, seen: Rc<Cell<(i32, usize)>>) {
        let count = make::<i32>(&c);
        let name = make::<String>(&c);
        count.set(|n| *n += 1);
        name.set(|s| s.push('x'));
        seen.set((*count.read(), name.read().len()));
    }

    #[test]
    fn one_call_site_can_hold_states_of_different_types() {
        let seen = Rc::new(Cell::new((0, 0)));
        let mut runtime = Runtime::new(Helper { seen: seen.clone() });

        runtime.event(&click());
        assert_eq!(seen.get(), (1, 1));
        runtime.event(&click());
        assert_eq!(seen.get(), (2, 2));
    }

    #[test]
    fn state_written_in_a_listener_is_seen_by_the_next_pass() {
        let seen = Rc::new(Cell::new(-1));
        let mut runtime = Runtime::new(Counter { seen: seen.clone() });

        runtime.event(&click());
        assert_eq!(seen.get(), 0);
        runtime.event(&click());
        assert_eq!(seen.get(), 1);
        runtime.event(&click());
        assert_eq!(seen.get(), 2);
    }

    #[test]
    fn init_runs_only_when_the_state_is_created() {
        let inits = Rc::new(Cell::new(0));
        let mut runtime = Runtime::new(Lazy {
            inits: inits.clone(),
        });

        runtime.event(&click());
        runtime.event(&click());
        runtime.event(&click());
        assert_eq!(inits.get(), 1);
    }

    #[test]
    fn state_is_dropped_when_its_component_stops_running() {
        let show = Rc::new(Cell::new(true));
        let seen = Rc::new(Cell::new(-1));
        let mut runtime = Runtime::new(Toggle {
            show: show.clone(),
            seen: seen.clone(),
        });

        runtime.event(&click());
        runtime.event(&click());
        runtime.event(&click());
        assert_eq!(seen.get(), 2);

        show.set(false);
        runtime.event(&click());
        show.set(true);
        runtime.event(&click());
        assert_eq!(seen.get(), 0);
    }

    #[test]
    fn a_render_does_not_keep_state_of_a_component_that_stopped_running() {
        let show = Rc::new(Cell::new(true));
        let seen = Rc::new(Cell::new(-1));
        let mut runtime = Runtime::new(Toggle {
            show: show.clone(),
            seen: seen.clone(),
        });
        let mut driver = TestDriver::new();

        runtime.event(&click());
        runtime.event(&click());
        runtime.event(&click());
        runtime.render(&mut driver).unwrap();
        assert_eq!(seen.get(), 3);

        show.set(false);
        runtime.event(&click());
        show.set(true);
        runtime.event(&click());
        assert_eq!(seen.get(), 0);
    }
}
