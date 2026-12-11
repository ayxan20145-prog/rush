use clap::Parser as ClapParser;

#[derive(ClapParser, Debug)]
#[command(name = "rush", version, about = "rust shell")]
pub struct Cli {
    pub input: Option<String>,
}
