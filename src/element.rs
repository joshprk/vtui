use core::ops::Deref;
use std::{
    any::Any,
    cell::{Cell, RefCell},
};

use bumpalo::Bump;
use ratatui::buffer::Buffer;

use crate::{
    layout::Region,
    runtime::{Context, Event},
};

pub trait Element {
    fn run(self, c: Component);
}

pub enum Pass<'a> {
    Render {
        context: &'a Context,
        buffer: RefCell<&'a mut Buffer>,
    },
    Update {
        context: RefCell<&'a mut Context>,
        event: &'a dyn Event,
        bump: &'a Bump,
        deferred: Cell<Option<&'a mut Deferred<'a>>>,
    },
}

impl<'a> Pass<'a> {
    pub fn run(&'a self, element: impl Element) {
        element.run(Component {
            pass: self,
            region: match self {
                Self::Render { buffer, .. } => buffer.borrow().area.into(),
                Self::Update { .. } => Region::zeroed(),
            },
        })
    }

    pub fn execute(&'a self) {
        if let Self::Update { deferred, .. } = self {
            while let Some(current) = deferred.take() {
                deferred.set(current.next.take());
                (current.function)();
            }
        }
    }

    fn defer(&self, function: impl FnOnce() + 'a) {
        let Self::Update { bump, deferred, .. } = self else {
            panic!("Pass::defer can only be used during updates");
        };

        let mut function = Some(function);

        let new = bump.alloc(Deferred {
            next: deferred.take(),
            function: move || {
                if let Some(func) = function.take() {
                    func();
                }
            },
        });

        deferred.set(Some(new));
    }
}

pub struct Deferred<'a, F: ?Sized = dyn FnMut() + 'a> {
    next: Option<&'a mut Deferred<'a>>,
    function: F,
}

pub struct Component<'a> {
    pass: &'a Pass<'a>,
    region: Region,
}

impl<'a> Component<'a> {
    pub fn compose(self, callback: impl FnOnce(&mut Ui) + 'a) {
        match self.pass {
            Pass::Render { .. } => callback(&mut Ui { parent: self }),
            Pass::Update { .. } => self.pass.defer(|| callback(&mut Ui { parent: self })),
        }
    }

    pub fn render(&self, callback: impl Fn(&mut Canvas) + 'a) {
        if let Pass::Render { buffer, .. } = self.pass {
            callback(&mut Canvas {
                buffer: &mut buffer.borrow_mut(),
                region: self.region,
            });
        }
    }

    pub fn listen<E: Event>(&self, callback: impl FnOnce(&mut EventData<E>) + 'a) {
        if let Pass::Update { context, event, .. } = self.pass {
            let Some(event) = (*event as &dyn Any).downcast_ref::<E>() else {
                return;
            };

            self.pass.defer(move || {
                callback(&mut EventData {
                    context: &mut context.borrow_mut(),
                    event,
                });
            });
        }
    }
}

pub struct Canvas<'a> {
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

impl<E: Event> EventData<'_, E> {
    pub fn request_shutdown(&mut self) {
        self.context.request_shutdown();
    }
}

impl<E: Event> Deref for EventData<'_, E> {
    type Target = E;

    fn deref(&self) -> &Self::Target {
        self.event
    }
}

pub struct Ui<'a> {
    parent: Component<'a>,
}

impl<'a> Ui<'a> {
    #[track_caller]
    pub fn element(&mut self, element: impl Element) {
        element.run(Component {
            pass: self.parent.pass,
            region: self.parent.region,
        });
    }
}
