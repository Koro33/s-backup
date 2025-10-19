use s_backup::{
    Args, Commands, config::parse_config, error::BackupError, init_tracing, rclone::rclone_process,
    utils::graceful_shutdown,
};

use chrono::Utc;
use clap::Parser;
use cron::Schedule;
use std::{path::Path, str::FromStr, time::Duration};
use tokio::{task::JoinSet, time::sleep};
use tokio_util::sync::CancellationToken;
use tracing::{error, info};

#[tokio::main]
async fn main() -> Result<(), BackupError> {
    init_tracing();

    let args = Args::parse();
    match &args.command {
        Commands::Run {
            config,
            rclone_config,
        } => {
            run(config, rclone_config.as_ref()).await?;
        }
        Commands::Test { config } => test(config).await?,
    }
    Ok(())
}

async fn run<P>(config_path: P, rclone_config_path: Option<P>) -> Result<(), BackupError>
where
    P: AsRef<Path>,
{
    // parse config
    let jobs = parse_config(&config_path).await.inspect_err(|_e| {
        error!(
            "read config failed at `{}`",
            &config_path.as_ref().display()
        );
    })?;

    let mut task_set = JoinSet::new();
    let cancel_token = CancellationToken::new();
    let rclone_config_path = rclone_config_path.map(|p| p.as_ref().to_path_buf());

    for job in jobs {
        let cancel_token_1 = cancel_token.clone();
        let cancel_token_2 = cancel_token.clone();
        let rclone_config_path = rclone_config_path.clone();

        task_set.spawn(async move {
            info!(
                "Starting job: `{}`, with cron expression `{}`",
                &job.name, &job.cron
            );

            let schedule = Schedule::from_str(&job.cron).unwrap();
            let queue_schedule = schedule.upcoming_owned(Utc);
            for next in queue_schedule {
                let duration_to_wait = next.signed_duration_since(Utc::now());
                if duration_to_wait.num_seconds() < 0 {
                    continue;
                }
                info!(
                    "[{}] -> Next run: {}, {}s to wait",
                    &job.name,
                    next,
                    duration_to_wait.num_seconds()
                );
                tokio::select! {
                    _ = cancel_token_1.cancelled() => {
                        break;
                    },
                    _ = sleep(Duration::from_secs(duration_to_wait.num_seconds() as u64)) => {},
                }

                for dst in &job.dsts {
                    let mut args = Vec::new();
                    args.push("sync".to_string());

                    if cfg!(debug_assertions) {
                        args.extend(
                            ["-v", "--dry-run", "--config", "./tests/rclone.conf"]
                                .iter()
                                .map(|s| s.to_string()),
                        );
                    } else if let Some(rclone_config_path) = rclone_config_path.clone() {
                        args.extend(
                            ["--config", &rclone_config_path.to_string_lossy()]
                                .iter()
                                .map(|s| s.to_string()),
                        );
                    }

                    args.extend(job.global_options.clone());
                    args.push(job.src.clone());
                    args.push(dst.to_owned());
                    args.extend(job.filter_options.clone());

                    info!("[{}] -> Running, sync to {:?}", &job.name, dst);

                    if rclone_process(&args, cancel_token_2.clone()).await.is_err() {
                        continue;
                    };
                }

                // wait 1 second before next schedule, to avoid scheduling issues
                sleep(Duration::from_secs(1)).await;
            }
        });
    }

    // Handle graceful shutdown
    task_set.spawn(async move {
        graceful_shutdown().await;
        cancel_token.cancel();
        info!("shutdown signal received, waiting for tasks to finish...");
    });

    while let Some(res) = task_set.join_next().await {
        res.unwrap();
    }

    Ok(())
}

// let backoff = ExponentialBackoffMaker::new(
//     Duration::from_secs(1),
//     Duration::from_secs(600),
//     2.0,
//     HasherRng::default(),
// )?
// .make_backoff();

async fn test(config_path: &str) -> Result<(), BackupError> {
    // check config file syntax
    let _config = parse_config(config_path).await.map_err(|e| {
        error!("❌ read config failed at `{}`: {}", config_path, e);
        e
    })?;
    info!("✅ config file syntax is ok");

    Ok(())
}
