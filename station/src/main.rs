//! Werkudoro base station entry point.
//!
//! See [`../README.md`](../README.md) for the architecture overview. This
//! module only wires the CLI together; the work is in:
//!   - [`udp`]    — UDP socket bound to `--telemetry-port`
//!   - [`server`] — axum HTTP server + WebSocket broadcast
//!   - [`mock`]   — synthetic telemetry generator (when no robot is online)
//!   - [`logs`]   — CSV logger for each station session

use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use tracing::{info, warn};

mod logs;
mod mock;
mod server;
mod udp;
mod ws;

/// Command-line options for `cargo run -p station`.
#[derive(Parser, Debug)]
#[command(name = "station", version, about = "Werkudoro base station")]
pub struct Cli {
    /// HTTP bind address for the dashboard.
    #[arg(long, default_value = "0.0.0.0:8000")]
    pub addr: SocketAddr,

    /// UDP port to listen on for robot telemetry frames.
    #[arg(long, default_value_t = 9009)]
    pub telemetry_port: u16,

    /// Generate fake telemetry instead of expecting a live robot. Useful while
    /// the firmware is still being built or while the robot is offline.
    #[arg(long, default_value_t = false)]
    pub mock: bool,

    /// Where to write the CSV session log. Defaults to `station/logs/<ts>.csv`.
    #[arg(long)]
    pub log_file: Option<std::path::PathBuf>,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialise structured logging. `RUST_LOG=station=debug` to enable debug.
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("station=info".parse()?),
        )
        .compact()
        .init();

    let cli = Cli::parse();
    info!(?cli.addr, ?cli.telemetry_port, mock = cli.mock, "station startup");

    // Shared state across handling tasks.
    let bus = ws::TelemetryBus::default();
    let logger = logs::Logger::start(cli.log_file.clone())?;
    let state = Arc::new(server::AppState {
        telemetry: bus.clone(),
        logger,
        config_tx: udp::ConfigSender::new(),
    });

    // Inbound side: either a real UDP listener or a mock generator.
    let inbound_task = if cli.mock {
        info!("running in --mock mode; no real robot expected");
        tokio::spawn(mock::run(bus.clone(), state.logger.clone()))
    } else {
        info!(
            port = cli.telemetry_port,
            "listening for telemetry over UDP"
        );
        tokio::spawn(udp::listen(
            cli.telemetry_port,
            bus.clone(),
            state.logger.clone(),
        ))
    };

    // Outbound side: HTTP + WebSocket + static assets.
    let app = server::router(state.clone());
    let listener = tokio::net::TcpListener::bind(cli.addr).await?;
    info!(addr = %cli.addr, "dashboard online — open this URL in a browser");
    let web_task = tokio::spawn(async move { axum::serve(listener, app).await });

    tokio::select! {
      r = inbound_task => warn!(?r, "inbound task exited"),
      r = web_task    => warn!(?r, "web task exited"),
    }
    Ok(())
}
