use cron::Schedule;
use serde::{Deserialize, Serialize};
use std::{path::Path, str::FromStr as _};
use tokio::fs;
use tracing::error;

use crate::error::BackupError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub backup: Vec<BackupConfig>,
    pub global: GlobalConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalConfig {
    pub cron: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupConfig {
    pub name: String,
    pub src: String,
    pub dsts: Vec<String>,
    pub cron: Option<String>,
    #[serde(default)]
    pub filter_options: String,
    #[serde(default)]
    pub global_options: String,
}

#[derive(Debug, Clone)]
pub struct BackupJob {
    pub name: String,
    pub src: String,
    pub dsts: Vec<String>,
    pub cron: String,
    pub filter_options: Vec<String>,
    pub global_options: Vec<String>,
}

pub async fn parse_config<P>(path: P) -> Result<Vec<BackupJob>, BackupError>
where
    P: AsRef<Path>,
{
    let content = fs::read_to_string(path)
        .await
        .map_err(|e| BackupError::Config(format!("read config file error: {}", e)))?;
    let config: Config = toml::from_str(&content)
        .map_err(|e| BackupError::Config(format!("parse config file error: {}", e)))?;

    // check if there is a deplicated backup name
    if config
        .backup
        .iter()
        .map(|b| &b.name)
        .collect::<std::collections::HashSet<_>>()
        .len()
        != config.backup.len()
    {
        error!("duplicated backup name found in config");
        return Err(BackupError::Config("duplicated backup name".to_string()));
    }

    // check cron format
    if let Some(cron) = &config.global.cron
        && Schedule::from_str(cron).is_err()
    {
        return Err(BackupError::Config(format!(
            "invalid cron expression `{}` in global section",
            cron
        )));
    }
    for b in &config.backup {
        if let Some(cron) = &b.cron
            && Schedule::from_str(cron).is_err()
        {
            return Err(BackupError::Config(format!(
                "invalid cron expression `{}` in backup section `{}`",
                cron, b.name
            )));
        }
    }

    let job = config
        .backup
        .into_iter()
        .map(|b| BackupJob {
            name: b.name,
            src: b.src,
            dsts: b.dsts,
            cron: b.cron.unwrap_or_else(|| {
                // Default cron expression: "* 0 3 * * *" runs at 3 AM every day.
                config
                    .global
                    .cron
                    .clone()
                    .unwrap_or_else(|| "* 0 3 * * *".to_string())
            }),
            filter_options: b
                .filter_options
                .split_whitespace()
                .filter(|&s| !s.is_empty())
                .map(|s| s.to_string())
                .collect(),
            global_options: b
                .global_options
                .split_whitespace()
                .filter(|&s| !s.is_empty())
                .map(|s| s.to_string())
                .collect(),
        })
        .collect();

    Ok(job)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[tokio::test]
    async fn test_read_config() {
        let path = Path::new("./tests/config/s-backup.toml");
        let content = fs::read_to_string(path).await.unwrap();
        let config: Config = toml::from_str(&content).unwrap();
        println!("{:#?}", config);
        // assert_eq!(config.backup.len(), 3);

        let backup_job = parse_config(path).await.unwrap();
        println!("{:#?}", backup_job);
    }
}
