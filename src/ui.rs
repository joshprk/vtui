use ratatui::buffer::Buffer;

use crate::{
    element::Element,
    layout::LogicalRect,
    runtime::{Context, Event},
};

pub struct Ui<'a> {
    context: &'a mut Context,
    pass: Pass<'a>,
    options: UiOptions,
}

impl<'a> Ui<'a> {
    pub(crate) fn render(
        context: &'a mut Context,
        buffer: &'a mut Buffer,
        rect: LogicalRect,
    ) -> Self {
        Self {
            context,
            pass: Pass::Render { buffer, rect },
            options: UiOptions::default(),
        }
    }

    pub(crate) fn update(context: &'a mut Context, event: &'a dyn Event) -> Self {
        Self {
            context,
            pass: Pass::Update { event },
            options: UiOptions::default(),
        }
    }
}

impl Ui<'_> {
    pub fn element(&mut self, element: impl Element) {
        let ui = Ui {
            context: self.context,
            pass: match self.pass {
                Pass::Render {
                    ref mut buffer,
                    rect,
                } => Pass::Render { buffer, rect },
                Pass::Update { event } => Pass::Update { event },
            },
            options: UiOptions::default(),
        };

        element.build(ui);
        self.reset();
    }

    pub fn reset(&mut self) -> &mut Self {
        self.options = UiOptions::default();
        self
    }
}

#[derive(Default)]
struct UiOptions;

enum Pass<'a> {
    Render {
        buffer: &'a mut Buffer,
        rect: LogicalRect,
    },
    Update {
        event: &'a dyn Event,
    },
}
