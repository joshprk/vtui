use std::{
    any::Any,
    io,
    sync::mpsc::{Receiver, SendError, Sender, channel},
    time::{Duration, Instant},
};

use ratatui::backend::Backend;
use thiserror::Error;

use crate::{drivers::Driver, element::Element, layout::{LogicalRect, Viewport}};

pub trait Event: Any + Send {}

pub struct Runtime<T: Element> {
    bus: Receiver<Box<dyn Event>>,
    context: Context,
    root: T,
}

impl<T: Element> Runtime<T> {
    pub fn new(root: T) -> Self {
        let (context, bus) = Context::channel();
        Self { bus, context, root }
    }

    pub fn render<D>(&mut self, driver: &mut D) -> Result<(), RuntimeError>
    where
        D: Driver,
        RuntimeError: From<<<D as Driver>::Backend as Backend>::Error>,
    {
        driver.terminal().draw(|frame| {
            let rect = frame.area();
            let buffer = frame.buffer_mut();
            self.root.clone().render(&mut self.context, buffer, rect);
        })?;

        Ok(())
    }

    pub fn update(&mut self) {
        let mut propagate_event = |event: &Box<dyn Event>| {
            self.root
                .clone()
                .update(&mut self.context, event.as_ref());
        };

        let deadline = Instant::now() + Duration::from_millis(16);
        let event = self.bus.recv().unwrap();

        propagate_event(&event);

        while let Ok(event) = self.bus.recv_timeout(deadline - Instant::now()) {
            propagate_event(&event);
        }
    }

    pub fn should_exit(&self) -> bool {
        self.context.shutdown_requested
    }

    pub fn handle(&self) -> &RuntimeHandle {
        &self.context.handle
    }
}

#[derive(Clone)]
pub struct RuntimeHandle {
    inner: Sender<Box<dyn Event>>,
}

impl RuntimeHandle {
    pub fn send(&self, event: Box<dyn Event>) -> Result<(), SendError<Box<dyn Event>>> {
        self.inner.send(event)
    }
}

#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error(transparent)]
    Io(#[from] io::Error),
}

pub struct Context {
    pub handle: RuntimeHandle,
    pub shutdown_requested: bool,
    pub viewport: Viewport,
}

impl Context {
    pub fn channel() -> (Self, Receiver<Box<dyn Event>>) {
        let (tx, rx) = channel();
        let context = Context {
            handle: RuntimeHandle { inner: tx },
            shutdown_requested: false,
            viewport: Viewport::default(),
        };
        (context, rx)
    }
}
