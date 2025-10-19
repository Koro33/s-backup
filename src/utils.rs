use tokio::signal;

pub async fn graceful_shutdown() {
    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
        tracing::warn!("signal SIGTERM received");
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install signal handler");
        tracing::warn!("signal CTRL_C received");
    };

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
