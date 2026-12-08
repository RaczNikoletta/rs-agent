mod agent;
mod config;
mod llm;
mod tools;

use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "rs-agent")]
#[command(about = "An AI-powered autonomous coding agent")]
struct Args {
    /// Task to execute
    #[arg(short, long)]
    task: String,
}


#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();

    let args = Args::parse();

    let config = config::Config::from_env()?;

    tracing::info!(?config, "rs-agent initialized");

    println!("================================");
    println!("          RS AGENT");
    println!("================================");
    println!("Task: {}", args.task);
    println!("Status: Ready");

    Ok(())
}
