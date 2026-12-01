#![cfg_attr(docsrs, feature(doc_cfg))]
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/andreinbio/rustydav/main/assets/logo-icon.svg",
    html_favicon_url = "https://raw.githubusercontent.com/andreinbio/rustydav/main/assets/logo-icon.svg"
)]
#![doc = include_str!("../README.md")]

pub mod builder;
pub mod client;
pub mod error;

// --- Client & Error Types ---
pub use builder::WebDavClientBuilder;
pub use client::WebDavClient;
pub use error::{RustyDavError, WebDavStatusError};

// --- Success & Utility Path Types ---
pub use reqwest::{Method, Response};

// --- Error Path Types ---
pub use reqwest::StatusCode;
pub mod header {
    pub use reqwest::header::HeaderMap;
    pub use reqwest::header::HeaderName;
    pub use reqwest::header::HeaderValue;
}

// --- Blocking Client Module ---
#[cfg(feature = "blocking")]
#[cfg_attr(docsrs, doc(cfg(feature = "blocking")))]
pub mod blocking_client;

#[cfg(feature = "blocking")]
#[cfg_attr(docsrs, doc(cfg(feature = "blocking")))]
pub use blocking_client::WebDavBlockingClient;

#[cfg(feature = "blocking")]
#[cfg_attr(docsrs, doc(cfg(feature = "blocking")))]
pub mod blocking {
    pub use reqwest::blocking::Response;
}

pub(crate) mod utils;
