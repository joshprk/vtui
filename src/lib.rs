pub use crate::launch::launch;

pub mod prelude {
    pub use crate::element::{Component, Element};
    pub use vtui_macros::component;
}

pub mod events {
    use crate::runtime::Event;

    pub struct Tick;
    impl Event for Tick {}
}

pub(crate) mod drivers;
pub(crate) mod element;
pub(crate) mod launch;
pub(crate) mod layout;
pub(crate) mod runtime;
