pub use crate::launch::launch;

pub mod events;
pub mod input;

pub mod prelude {
    pub use crate::element::{Component, Element};
    pub use crate::id::ComponentId;
    pub use crate::input::{
        KeyCode, MediaKeyCode, ModifierKeyCode, ModifierKeyDirection, MouseButton,
        MouseScrollDirection,
    };
    pub use vtui_macros::component;
}

mod drivers;
mod element;
mod id;
mod launch;
mod layout;
mod runtime;
