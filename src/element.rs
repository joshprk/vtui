use std::{cell::RefCell, ops::Deref};

use ratatui::buffer::Buffer;

use crate::{
    layout::LogicalRect, runtime::{Context, Event}, ui::Ui,
};

pub trait Element: Clone {
    fn run(self, c: Component);

    fn render(self, context: &mut Context, buffer: &mut Buffer, rect: impl Into<LogicalRect>) {
        let ui = RefCell::new(Ui::render(context, buffer, rect.into()));
        self.run(Component { ui })
    }

    fn update(self, context: &mut Context, event: &dyn Event) {
        let ui = RefCell::new(Ui::update(context, event));
        self.run(Component { ui })
    }
}

pub struct Component<'a> {
    ui: RefCell<Ui<'a>>,
}

impl Component<'_> {
    pub fn compose(self, callback: impl FnOnce(&mut Ui) + 'static) {
        callback(&mut self.ui.into_inner());
    }

    pub fn render(&self, callback: impl Fn(&mut Canvas) + 'static) {}
    pub fn listen<E: Event>(&self, callback: impl FnOnce(&mut EventData<E>) + 'static) {}
}

pub struct Canvas<'a> {
    context: &'a Context,
    buffer: &'a mut Buffer,
    rect: LogicalRect,
}

impl Canvas<'_> {
    pub fn buffer(&self) -> &Buffer {
        self.buffer
    }

    pub fn buffer_mut(&mut self) -> &mut Buffer {
        self.buffer
    }

    pub fn area(&self) -> LogicalRect {
        self.rect
    }
}

pub struct EventData<'a, E: Event> {
    context: &'a mut Context,
    event: &'a E,
}

impl<E: Event> EventData<'_, E> {
    pub fn request_shutdown(&mut self) {
        self.context.shutdown_requested = true;
    }
}

impl<'a, E: Event> Deref for EventData<'a, E> {
    type Target = E;

    fn deref(&self) -> &Self::Target {
        self.event
    }
}
