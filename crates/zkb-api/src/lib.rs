//! Shared API types for CLI and HTTP interfaces

pub mod error;
pub mod request;
pub mod response;

pub use error::ApiError;
pub use response::ApiResponse;
