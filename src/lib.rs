//! Store files in [noglobe](https://noglobe.io) object storage, give people
//! links to them that end by themselves, and administer the storage.
//!
//! - [`Client`] is for applications: files and links.
//! - [`Admin`] is for administration: buckets, users, access keys, policies
//!   and the cluster.
//!
//! There is no login: each request is signed with an access key. Both types
//! can be cloned cheaply and used from many tasks and threads at the same
//! time. They need a [tokio](https://tokio.rs) runtime.
//!
//! ```no_run
//! use std::time::Duration;
//! use noglobe::{Client, LinkOptions, UploadOptions};
//!
//! # async fn run(pdf: Vec<u8>, secret_key: &str) -> Result<(), noglobe::Error> {
//! const DAY: Duration = Duration::from_secs(86_400);
//!
//! let storage = Client::new("https://files.example.com", "AKIAIOSFODNN7EXAMPLE", secret_key)?;
//! let options = UploadOptions::default().expires_in(90 * DAY);
//! storage.upload("statements", "2026/12/customer-1842.pdf", pdf, options).await?;
//!
//! let options = LinkOptions::default().download_as("Statement December 2026.pdf");
//! let link = storage.create_link("statements", "2026/12/customer-1842.pdf", 30 * DAY, options)?;
//! # Ok(()) }
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod admin;
// Written by clients/generate.mjs in the noglobe repository.
#[allow(missing_docs)]
#[rustfmt::skip]
mod calls;
mod client;
mod connection;
mod error;
mod payload;
mod text;
mod time;

pub use admin::Admin;
pub(crate) use admin::path;
pub use calls::*;
pub use client::{Client, LinkOptions, List, ListedObject, ObjectInfo, UploadForm, UploadFormOptions, UploadOptions, Uploaded};
pub use error::Error;
pub use reqwest::{Body, Method, Response};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
