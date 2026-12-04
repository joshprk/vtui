use core::{any::Any, time::Duration};
use std::{
    io,
    sync::mpsc::{Receiver, Sender, channel},
    time::Instant,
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
        let (tx, rx) = channel();
        Self {
            bus: rx,
            context: Context {
                handle: RuntimeHandle { inner: tx },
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
            Ui::render(&mut self.context, buffer, region).element(self.root.clone());
        })?;

        Ok(())
    }

    pub fn update(&mut self) {
        let mut propagate_event = |event: &dyn Event| {
            Ui::update(&mut self.context, event).element(self.root.clone());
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

pub struct Context {
    handle: RuntimeHandle,
    exit_requested: bool,
}

impl Context {
    pub fn request_shutdown(&mut self) {
        self.exit_requested = true;
    }
}
