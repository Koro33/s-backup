use thiserror::Error;

#[derive(Error, Debug)]
pub enum BackupError {
    #[error("Rclone Error `{0}`")]
    Rclone(String),
    #[error("Config Error `{0}`")]
    Config(String),
    #[error("Unknown Error `{0}`")]
    Unknown(String),
}
