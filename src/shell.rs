use std::{env, path::PathBuf};

pub struct Shell {
    running: bool,
    cwd: PathBuf,
}

impl Shell {
    pub fn new() -> Self {
        Self {
            running: true,
            cwd: env::current_dir().unwrap(),
        }
    }

    pub fn run(&mut self) {
        while self.running {
            todo!();
        }
    }
}
