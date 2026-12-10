pub use crate::channels::{Channel, ChannelError, ChannelRecv, ChannelSender};
pub use crate::launch::launch;
pub use crate::layout::Region;
pub use crate::state::State;

pub mod events;
pub mod identity;
pub mod input;
pub mod layout;

pub mod prelude {
    pub use crate::element::{Component, Element};
    pub use crate::input::{
        KeyCode, MediaKeyCode, ModifierKeyCode, ModifierKeyDirection, MouseButton,
        MouseScrollDirection,
    };
    pub use vtui_macros::component;
}

mod channels;
mod drivers;
mod element;
mod launch;
mod runtime;
mod state;

#[cfg(test)]
extern crate self as vtui;

#[cfg(test)]
mod tests;
