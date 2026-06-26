use std::{net::SocketAddr, process::Command, sync::Arc};

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
};
use clap::Parser;
use serde::{Deserialize, Serialize};
use tokio::{net::TcpListener, signal, task};
use tracing::{error, info};

#[derive(Parser, Debug)]
#[command(author, version, about = "A password protected remote command runner")]
struct Cli {
    #[arg(long, help = "Password required to call the HTTP endpoint")]
    pwd: String,

    #[arg(long, default_value = "0.0.0.0", help = "Host to listen on")]
    host: String,

    #[arg(long, default_value_t = 8080, help = "Port to listen on")]
    port: u16,
}

#[derive(Clone)]
struct AppState {
    password: Arc<str>,
}

#[derive(Debug, Deserialize)]
struct RunRequest {
    command: String,
    password: String,
}

#[derive(Debug, Serialize)]
struct RunResponse {
    success: bool,
    exit_code: i32,
    stdout: String,
    stderr: String,
    combined_log: String,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();

    let cli = Cli::parse();
    let listen_addr: SocketAddr = format!("{}:{}", cli.host, cli.port).parse()?;

    let state = AppState {
        password: Arc::<str>::from(cli.pwd),
    };

    let app = Router::new()
        .route("/run", post(run_command))
        .with_state(state);

    let listener = TcpListener::bind(listen_addr).await?;
    info!("service started on http://{}", listen_addr);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn run_command(
    State(state): State<AppState>,
    Json(payload): Json<RunRequest>,
) -> Result<Json<RunResponse>, AppError> {
    if payload.password != state.password.as_ref() {
        return Err(AppError::new(
            StatusCode::UNAUTHORIZED,
            "password is incorrect",
        ));
    }

    let command = payload.command.trim().to_owned();
    if command.is_empty() {
        return Err(AppError::new(
            StatusCode::BAD_REQUEST,
            "command must not be empty",
        ));
    }

    let result = task::spawn_blocking(move || execute_command(&command))
        .await
        .map_err(|err| {
            error!("command task failed: {err}");
            AppError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "failed to join command task",
            )
        })?
        .map_err(|err| {
            error!("command execution failed: {err}");
            AppError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "failed to execute command",
            )
        })?;

    Ok(Json(result))
}

fn execute_command(command: &str) -> std::io::Result<RunResponse> {
    let output = Command::new("sh").arg("-c").arg(command).output()?;

    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let exit_code = output.status.code().unwrap_or(-1);

    let combined_log = match (stdout.is_empty(), stderr.is_empty()) {
        (false, false) => format!("stdout:\n{stdout}\n\nstderr:\n{stderr}"),
        (false, true) => stdout.clone(),
        (true, false) => stderr.clone(),
        (true, true) => String::new(),
    };

    Ok(RunResponse {
        success: output.status.success(),
        exit_code,
        stdout,
        stderr,
        combined_log,
    })
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(err) = signal::ctrl_c().await {
            error!("failed to listen for ctrl-c: {err}");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};

        match signal(SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(err) => {
                error!("failed to install SIGTERM handler: {err}");
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("shutdown signal received");
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with_target(false)
        .compact()
        .init();
}

struct AppError {
    status: StatusCode,
    message: String,
}

impl AppError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let body = Json(ErrorResponse {
            error: self.message,
        });
        (self.status, body).into_response()
    }
}
