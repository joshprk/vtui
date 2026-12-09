//! Helpers shared by the crate's tests.

use core::convert::Infallible;

use ratatui::{Terminal, backend::TestBackend};

use crate::{drivers::Driver, events::MouseDown, input::MouseButton};

/// A driver that renders into an in-memory terminal.
pub(crate) struct TestDriver(Terminal<TestBackend>);

impl TestDriver {
    pub(crate) fn new() -> Self {
        Self(Terminal::new(TestBackend::new(4, 2)).unwrap())
    }
}

impl Driver for TestDriver {
    type Backend = TestBackend;

    fn setup(&mut self) -> Result<(), Infallible> {
        Ok(())
    }

    fn teardown(self) -> Result<(), Infallible> {
        Ok(())
    }

    fn terminal(&mut self) -> &mut Terminal<TestBackend> {
        &mut self.0
    }
}

pub(crate) fn click() -> MouseDown {
    MouseDown {
        x: 0,
        y: 0,
        button: MouseButton::Left,
    }
}
