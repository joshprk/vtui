use core::{cell::RefCell, ops::Deref};
use std::{any::Any, ops::DerefMut};

use ratatui::buffer::Buffer;

use crate::{
    layout::LogicalRect,
    runtime::{Context, Event},
};

pub trait Element: Clone {
    fn run(self, c: Component);
}

pub enum Ui<'a> {
    Render {
        context: &'a Context,
        buffer: &'a mut Buffer,
        area: LogicalRect,
    },
    Update {
        context: &'a mut Context,
        event: &'a dyn Event,
        listeners: Vec<Box<dyn FnOnce(&mut Context) + 'a>>,
    },
}

impl<'a> Ui<'a> {
    pub fn element(&mut self, element: impl Element) {
        let ui = RefCell::new(self.reborrow());
        element.run(Component { ui });
    }

    pub fn reborrow<'child>(&'child mut self) -> Ui<'child> {
        match self {
            Self::Render {
                context,
                buffer,
                area,
            } => Ui::Render {
                context,
                buffer,
                area: *area,
            },
            Self::Update { context, event, .. } => Ui::Update {
                context,
                event: *event,
                listeners: Vec::new(),
            },
        }
    }
}

impl Drop for Ui<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }

        if let Self::Update {
            context, listeners, ..
        } = self
        {
            for listener_fn in std::mem::take(listeners) {
                listener_fn(context);
            }
        }
    }
}

pub struct Component<'a> {
    ui: RefCell<Ui<'a>>,
}

impl<'a> Component<'a> {
    pub fn compose(self, callback: impl FnOnce(&mut Ui) + 'a) {
        callback(&mut self.ui.into_inner());
    }

    pub fn render(&self, callback: impl Fn(&mut Canvas) + 'a) {
        if let Ui::Render {
            context,
            buffer,
            area,
        } = self.ui.borrow_mut().deref_mut()
        {
            callback(&mut Canvas {
                context,
                buffer,
                area: *area,
            });
        }
    }

    pub fn listen<E: Event>(&self, callback: impl FnOnce(&mut EventData<E>) + 'a) {
        if let Ui::Update {
            event, listeners, ..
        } = self.ui.borrow_mut().deref_mut()
        {
            let Some(event) = (*event as &dyn Any).downcast_ref::<E>() else {
                return;
            };

            listeners.push(Box::new(|context| {
                callback(&mut EventData { context, event });
            }));
        }
    }
}

pub struct Canvas<'a> {
    context: &'a Context,
    buffer: &'a mut Buffer,
    area: LogicalRect,
}

impl Canvas<'_> {
    pub fn buffer(&self) -> &Buffer {
        self.buffer
    }

    pub fn buffer_mut(&mut self) -> &mut Buffer {
        self.buffer
    }

    pub fn area(&self) -> LogicalRect {
        self.area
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
