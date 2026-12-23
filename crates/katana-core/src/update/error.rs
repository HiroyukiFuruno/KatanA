use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckUpdateError {
    NetworkUnreachable,
    NetworkTimedOut,
    ServerStatus(u16),
    ProxyFailed,
    InvalidPayload,
    StorageFull,
    PermissionDenied,
    InsufficientStorage {
        required_bytes: u64,
        available_bytes: u64,
    },
    Other(String),
}

impl CheckUpdateError {
    pub fn i18n_key(&self) -> &'static str {
        match self {
            Self::NetworkUnreachable => "update_check_error_network_unreachable",
            Self::NetworkTimedOut => "update_check_error_network_timed_out",
            Self::ServerStatus(_) => "update_check_error_server_status",
            Self::ProxyFailed => "update_check_error_proxy_failed",
            Self::InvalidPayload => "update_check_error_invalid_payload",
            Self::StorageFull => "update_install_error_storage_full",
            Self::PermissionDenied => "update_install_error_permission_denied",
            Self::InsufficientStorage { .. } => "update_install_error_insufficient_storage",
            Self::Other(_) => "update_check_error_unknown",
        }
    }

    pub fn technical_detail(&self) -> Option<&str> {
        match self {
            Self::Other(detail) => Some(detail),
            _ => None,
        }
    }
}

impl fmt::Display for CheckUpdateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NetworkUnreachable => write!(formatter, "network unreachable"),
            Self::NetworkTimedOut => write!(formatter, "network timed out"),
            Self::ServerStatus(status) => write!(formatter, "server status: {status}"),
            Self::ProxyFailed => write!(formatter, "proxy failed"),
            Self::InvalidPayload => write!(formatter, "invalid update payload"),
            Self::StorageFull => write!(formatter, "not enough disk space for update"),
            Self::PermissionDenied => write!(formatter, "update file access denied"),
            Self::InsufficientStorage {
                required_bytes,
                available_bytes,
            } => write!(
                formatter,
                "update needs {required_bytes} bytes; {available_bytes} bytes available"
            ),
            Self::Other(detail) => write!(formatter, "{detail}"),
        }
    }
}

impl std::error::Error for CheckUpdateError {}

impl From<ureq::Error> for CheckUpdateError {
    fn from(error: ureq::Error) -> Self {
        match error {
            ureq::Error::StatusCode(status) => Self::ServerStatus(status),
            ureq::Error::Timeout(_) => Self::NetworkTimedOut,
            ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => Self::NetworkUnreachable,
            ureq::Error::InvalidProxyUrl | ureq::Error::ConnectProxyFailed(_) => Self::ProxyFailed,
            ureq::Error::Protocol(_)
            | ureq::Error::BodyStalled
            | ureq::Error::LargeResponseHeader(_, _)
            | ureq::Error::BodyExceedsLimit(_) => Self::InvalidPayload,
            ureq::Error::Io(error) => Self::from_io_error(error),
            ureq::Error::Json(_) => Self::InvalidPayload,
            _ => Self::Other(error.to_string()),
        }
    }
}

impl CheckUpdateError {
    pub fn from_preparation_error(error: anyhow::Error) -> Self {
        if let Some(classified) = error.downcast_ref::<Self>() {
            return classified.clone();
        }
        for cause in error.chain() {
            if let Some(io) = cause.downcast_ref::<std::io::Error>() {
                match io.kind() {
                    std::io::ErrorKind::StorageFull => return Self::StorageFull,
                    std::io::ErrorKind::PermissionDenied => return Self::PermissionDenied,
                    _ => {}
                }
            }
        }
        match error.downcast::<ureq::Error>() {
            Ok(error) => Self::from(error),
            Err(error) => Self::Other(format!("{error:#}")),
        }
    }

    fn from_io_error(error: std::io::Error) -> Self {
        match error.kind() {
            std::io::ErrorKind::StorageFull => Self::StorageFull,
            std::io::ErrorKind::PermissionDenied => Self::PermissionDenied,
            std::io::ErrorKind::TimedOut => Self::NetworkTimedOut,
            std::io::ErrorKind::ConnectionRefused
            | std::io::ErrorKind::ConnectionReset
            | std::io::ErrorKind::ConnectionAborted
            | std::io::ErrorKind::NotConnected
            | std::io::ErrorKind::AddrInUse
            | std::io::ErrorKind::AddrNotAvailable
            | std::io::ErrorKind::BrokenPipe
            | std::io::ErrorKind::UnexpectedEof => Self::NetworkUnreachable,
            _ => Self::Other(error.to_string()),
        }
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
