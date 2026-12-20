use std::fmt;

/*
 * Modelo de errores de dominio en Rust puro (cero dependencias externas).
 * Permite distinguir categorías de error en límites IPC, runtime y configuración.
 */
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    Config(String),
    Io(String),
    Process(String),
    HealthCheck(String),
    Ipc(String),
    LockPoisoned(String),
    InvalidInput(String),
    NotInitialized(String),
    Unsupported(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(msg)
            | Self::Io(msg)
            | Self::Process(msg)
            | Self::HealthCheck(msg)
            | Self::Ipc(msg)
            | Self::InvalidInput(msg)
            | Self::NotInitialized(msg)
            | Self::Unsupported(msg) => f.write_str(msg),
            Self::LockPoisoned(resource) => {
                write!(f, "No se pudo bloquear el estado '{}'", resource)
            }
        }
    }
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err.to_string())
    }
}

impl From<AppError> for String {
    fn from(err: AppError) -> Self {
        err.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::AppError;

    #[test]
    fn formats_lock_poisoned_and_converts_to_string() {
        let err = AppError::LockPoisoned("server".to_string());
        let msg: String = err.into();
        assert!(msg.contains("server"));
    }
}
