use core::{any::Any, cell::RefCell};
use std::ops::Deref;

use ratatui::buffer::Buffer;

use crate::{
    layout::Region,
    runtime::{Context, Event},
};

pub trait Element: Clone {
    fn run(self, c: Component);
}

pub enum Ui<'a> {
    Render {
        context: &'a Context,
        buffer: &'a mut Buffer,
        region: Region,
        options: UiOptions,
    },
    Update {
        context: &'a mut Context,
        event: &'a dyn Event,
        deferred: Vec<Box<dyn FnOnce(&mut Context) + 'a>>,
        options: UiOptions,
    },
}

impl<'a> Ui<'a> {
    pub(crate) fn render(context: &'a Context, buffer: &'a mut Buffer, region: Region) -> Self {
        Self::Render {
            context,
            buffer,
            region,
            options: UiOptions::default(),
        }
    }

    pub(crate) fn update(context: &'a mut Context, event: &'a dyn Event) -> Self {
        Self::Update {
            context,
            event,
            deferred: Vec::new(),
            options: UiOptions::default(),
        }
    }

    pub(crate) fn options_mut(&mut self) -> &mut UiOptions {
        match self {
            Self::Render { options, .. } => options,
            Self::Update { options, .. } => options,
        }
    }

    pub fn element(&mut self, element: impl Element) {
        let ui = RefCell::new(match self {
            Self::Render {
                context,
                buffer,
                region,
                ..
            } => Ui::render(context, buffer, *region),
            Self::Update { context, event, .. } => Ui::update(context, *event),
        });

        element.run(Component { ui });
        self.reset();
    }

    pub fn reset(&mut self) -> &mut Self {
        *self.options_mut() = UiOptions::default();
        self
    }
}

impl Drop for Ui<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }

        if let Ui::Update {
            context, deferred, ..
        } = self
        {
            for listener_fn in std::mem::take(deferred) {
                listener_fn(context);
            }
        }
    }
}

#[derive(Default)]
pub struct UiOptions {}

pub struct Component<'a> {
    ui: RefCell<Ui<'a>>,
}

impl<'a> Component<'a> {
    pub fn compose(self, callback: impl FnOnce(&mut Ui) + 'a) {
        callback(&mut *self.ui.borrow_mut());
    }

    pub fn render(&self, callback: impl Fn(&mut Canvas) + 'a) {
        if let Ui::Render {
            context,
            ref mut buffer,
            region,
            ..
        } = *self.ui.borrow_mut()
        {
            callback(&mut Canvas {
                context,
                buffer,
                region,
            });
        }
    }

    pub fn listen<E: Event>(&self, callback: impl FnOnce(&mut EventData<E>) + 'a) {
        if let Ui::Update {
            event,
            ref mut deferred,
            ..
        } = *self.ui.borrow_mut()
        {
            let Some(event) = (event as &dyn Any).downcast_ref::<E>() else {
                return;
            };

            deferred.push(Box::new(move |context: &mut Context| {
                callback(&mut EventData { context, event })
            }));
        }
    }
}

pub struct Canvas<'a> {
    context: &'a Context,
    buffer: &'a mut Buffer,
    region: Region,
}

impl Canvas<'_> {
    pub fn buffer_mut(&mut self) -> &mut Buffer {
        self.buffer
    }

    pub fn region(&self) -> Region {
        self.region
    }
}

pub struct EventData<'a, E: Event> {
    context: &'a mut Context,
    event: &'a E,
}

impl<'a, E: Event> EventData<'a, E> {
    pub fn request_shutdown(&mut self) {
        self.context.request_shutdown();
    }
}

impl<'a, E: Event> Deref for EventData<'a, E> {
    type Target = E;

    fn deref(&self) -> &Self::Target {
        self.event
    }
}
