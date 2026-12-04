use std::{
    any::Any,
    io,
    sync::mpsc::{Receiver, SendError, Sender, channel},
    time::{Duration, Instant},
};

use ratatui::backend::Backend;
use thiserror::Error;

use crate::{
    drivers::Driver,
    element::{Element, Ui},
};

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
            let buffer = frame.buffer_mut();
            let area = buffer.area.into();
            Ui::Render {
                context: &mut self.context,
                buffer,
                area,
            }
            .element(self.root.clone());
        })?;

        Ok(())
    }

    pub fn update(&mut self) {
        let mut propagate_event = |event: &dyn Event| {
            Ui::Update {
                context: &mut self.context,
                event,
                listeners: Vec::new(),
            }
            .element(self.root.clone());
        };

        let deadline = Instant::now() + Duration::from_millis(16);
        let event = self.bus.recv().unwrap();

        propagate_event(event.as_ref());

        while let Ok(event) = self.bus.recv_timeout(deadline - Instant::now()) {
            propagate_event(event.as_ref());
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
}

impl Context {
    pub fn channel() -> (Self, Receiver<Box<dyn Event>>) {
        let (tx, rx) = channel();
        let context = Context {
            handle: RuntimeHandle { inner: tx },
            shutdown_requested: false,
        };
        (context, rx)
    }
}
