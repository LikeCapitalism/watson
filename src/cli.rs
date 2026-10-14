use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "watson", about = "Check username existence across websites")]
pub struct Args {
    #[arg(required = true)]
    pub usernames: Vec<String>,

    #[arg(long, default_value_t = 10)]
    pub timeout: u64,

    #[arg(long, default_value_t = 30)]
    pub concurrency: usize,

    #[arg(long)]
    pub all: bool,

    #[arg(long)]
    pub json: bool,

    #[arg(long)]
    pub sites_file: Option<String>,
}
