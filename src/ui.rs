use ratatui::buffer::Buffer;

use crate::{
    element::Element,
    runtime::{Context, Event},
};

pub enum Ui<'a> {
    Render {
        context: &'a mut Context,
        buffer: &'a mut Buffer,
    },
    Update {
        context: &'a mut Context,
        event: &'a dyn Event,
    },
}

impl<'a> Ui<'a> {
    pub fn element(&'a mut self, element: impl Element) {
        let ui = match self {
            Self::Update { context, event } => Self::Update {
                context,
                event: *event,
            },
            Self::Render { context, buffer } => Self::Render { context, buffer },
        };

        element.build(ui);
    }
}
