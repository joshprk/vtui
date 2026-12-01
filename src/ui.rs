use core::hash::Hash;

use ratatui::buffer::Buffer;

use crate::{
    element::Element,
    layout::LogicalRect,
    runtime::{Context, Event},
};

enum UiPass<'a> {
    Render {
        buffer: &'a mut Buffer,
        rect: LogicalRect,
    },
    Update {
        event: &'a dyn Event,
    },
}

impl<'a> UiPass<'a> {
    fn reborrow(&'a mut self) -> UiPass<'a> {
        match self {
            Self::Render { buffer, rect } => Self::Render {
                buffer,
                rect: *rect,
            },
            Self::Update { event } => Self::Update { event: *event },
        }
    }
}

struct UiOptions;

pub struct Ui<'a> {
    context: &'a mut Context,
    options: UiOptions,
    pass: UiPass<'a>,
}

impl<'a> Ui<'a> {
    pub fn render(context: &'a mut Context, buffer: &'a mut Buffer, rect: LogicalRect) -> Self {
        Self {
            context,
            options: UiOptions,
            pass: UiPass::Render { buffer, rect },
        }
    }

    pub fn update(context: &'a mut Context, event: &'a dyn Event) -> Self {
        Self {
            context,
            options: UiOptions,
            pass: UiPass::Update { event },
        }
    }

    pub fn element(&'a mut self, element: impl Element) {
        element.build(Self {
            context: self.context,
            options: UiOptions,
            pass: self.pass.reborrow(),
        });
    }
}

impl Ui<'_> {
    pub fn key<K: Eq + Hash>(&mut self, key: K) {}
}
