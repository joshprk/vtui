use core::{any::Any, time::Duration};
use std::{
    io,
    sync::mpsc::{Receiver, SendError, Sender, channel},
    time::Instant,
};

use ratatui::backend::Backend;
use thiserror::Error;

use crate::{
    drivers::Driver,
    element::{Element, Pass, Ui},
    id::ComponentIds,
};

pub trait Event: Any + Send {}

pub struct Runtime<T: Element> {
    bus: Receiver<Box<dyn Event>>,
    context: Context,
    root: T,
}

impl<T: Element> Runtime<T> {
    pub fn new(root: T) -> Self {
        let (tx, rx) = channel();
        Self {
            bus: rx,
            context: Context {
                handle: RuntimeHandle { inner: tx },
                ids: ComponentIds::default(),
                exit_requested: false,
            },
            root,
        }
    }

    pub fn render<D>(&mut self, driver: &mut D) -> Result<(), RuntimeError>
    where
        D: Driver,
        RuntimeError: From<<<D as Driver>::Backend as Backend>::Error>,
    {
        driver.terminal().draw(|frame| {
            let buffer = frame.buffer_mut();
            let region = buffer.area.into();
            let pass = Pass::Render { buffer, region };
            Ui::root(&mut self.context, pass).run(self.root.clone());
        })?;

        Ok(())
    }

    pub fn update(&mut self) {
        let mut propagate_event = |event: &dyn Event| {
            let pass = Pass::Update {
                event,
                deferred: Default::default(),
            };
            Ui::root(&mut self.context, pass).run(self.root.clone());
        };

        let budget = Instant::now() + Duration::from_millis(16);
        let event = self.bus.recv().unwrap();

        propagate_event(event.as_ref());

        while let Ok(event) = self.bus.recv_timeout(budget - Instant::now()) {
            propagate_event(event.as_ref());
        }
    }

    pub fn should_exit(&self) -> bool {
        self.context.exit_requested
    }

    pub fn handle(&self) -> &RuntimeHandle {
        &self.context.handle
    }
}

#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error(transparent)]
    Io(#[from] io::Error),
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

pub struct Context {
    handle: RuntimeHandle,
    pub(crate) ids: ComponentIds,
    exit_requested: bool,
}

impl Context {
    pub fn request_shutdown(&mut self) {
        self.exit_requested = true;
    }
}
