use std::io;

use thiserror::Error;

use crate::{
    drivers::{CrosstermDriver, Driver},
    element::Element,
    runtime::Runtime,
};

struct LaunchBuilder;

impl LaunchBuilder {
    fn launch(self, root: impl Element + Clone) -> Result<(), LaunchError> {
        let mut runtime = Runtime::new(root);
        let mut driver = CrosstermDriver::new(io::stdout())?;
        let handle = runtime.handle();

        driver.setup()?;
        driver.handle_events(handle);

        loop {
            runtime.render(&mut driver)?;
            runtime.update();

            if runtime.should_exit() {
                break;
            }
        }

        driver.teardown()?;
        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum LaunchError {
    #[error(transparent)]
    Io(#[from] io::Error),
}

pub fn launch(root: impl Element + Clone) {
    LaunchBuilder.launch(root).unwrap();
}
