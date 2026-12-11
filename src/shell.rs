use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
};

pub struct Shell {
    running: bool,
    cwd: PathBuf,
    user: String,
    host: String,
}

impl Shell {
    pub fn new() -> Self {
        Self {
            running: true,
            cwd: env::current_dir().unwrap(),
            user: env::var("USER").unwrap_or("unknown".to_string()),
            host: fs::read_to_string("/etc/hostname")
                .unwrap()
                .trim()
                .to_string(),
        }
    }

    pub fn run(&mut self) {
        while self.running {
            self.prompt();

            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
        }
    }

    fn prompt(&self) {
        print!(
            "[{}@{}:{}]$ ",
            self.user,
            self.host,
            self.cwd.to_string_lossy()
        );
        io::stdout().flush().unwrap();
    }
}
