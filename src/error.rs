//! What can go wrong.

use std::io;

use reqwest::{Method, Response};
use serde::Deserialize;

use crate::text::xml_value;

/// Why a call failed.
///
/// ```no_run
/// # async fn run(storage: noglobe::Client) -> Result<(), noglobe::Error> {
/// use noglobe::Error;
///
/// match storage.download("notes", "todo.txt").await {
///     Ok(file) => println!("{}", file.text().await?),
///     Err(Error::Refused { code, .. }) if code == "NoSuchKey" => println!("nothing to do"),
///     Err(e) => return Err(e),
/// }
/// # Ok(()) }
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The server refused the request.
    #[error("{message} ({code}, HTTP {status})")]
    Refused {
        /// The HTTP status, for example 403.
        status: u16,
        /// A stable name such as `NoSuchKey` or `AccessDenied`.
        code: String,
        /// An explanation for people.
        message: String,
        /// Finds the request in the server's log. Empty if there is none.
        request_id: String,
    },
    /// The server could not be reached, or the connection broke. The text has
    /// the whole reason, down to the certificate or the operating system.
    #[error("the connection failed: {}", with_causes(&**.0))]
    Connection(Box<dyn std::error::Error + Send + Sync>),
    /// An argument is wrong. Nothing was stored.
    #[error("{0}")]
    Argument(String),
    /// A local file, or the stream to upload, could not be read or written.
    #[error(transparent)]
    Io(#[from] io::Error),
    /// The answer is not one of noglobe. Is the address right?
    #[error("unexpected answer: {0}")]
    Answer(String),
}

/// `reqwest` says what it did, and only its sources say why that failed.
fn with_causes(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(error) = cause {
        text = format!("{text}: {error}");
        cause = error.source();
    }
    text
}

impl Error {
    /// The code of a refusal, such as `NoSuchKey`.
    #[must_use]
    pub fn code(&self) -> Option<&str> {
        match self {
            Self::Refused { code, .. } => Some(code),
            _ => None,
        }
    }

    /// The HTTP status of a refusal.
    #[must_use]
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Refused { status, .. } => Some(*status),
            _ => None,
        }
    }

    pub(crate) fn argument(message: impl Into<String>) -> Self {
        Self::Argument(message.into())
    }

    /// Reads the reason out of an answer that is not a success.
    pub(crate) async fn from_response(method: &Method, response: Response) -> Self {
        #[derive(Deserialize)]
        struct Reason {
            error: String,
            message: String,
        }

        let status = response.status();
        let id = response.headers().get("x-amz-request-id");
        let request_id = id.and_then(|v| v.to_str().ok()).unwrap_or_default().into();
        // The status says enough if the rest of the answer does not arrive.
        let text = match *method {
            Method::HEAD => String::new(),
            _ => response.text().await.unwrap_or_default(),
        };
        // The management API answers in JSON, the S3 API in XML.
        let (code, message) = match serde_json::from_str::<Reason>(&text) {
            Ok(reason) => (Some(reason.error), Some(reason.message)),
            Err(_) => (xml_value(&text, "Code"), xml_value(&text, "Message")),
        };
        let usual = match status.as_u16() {
            403 => "AccessDenied",
            404 => "NotFound",
            412 => "PreconditionFailed",
            _ => "Unknown",
        };
        Self::Refused {
            status: status.as_u16(),
            code: code.unwrap_or_else(|| usual.into()),
            message: message.unwrap_or_else(|| {
                status
                    .canonical_reason()
                    .unwrap_or("no reason given")
                    .into()
            }),
            request_id,
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        // Our own body reports what is wrong with a file or a stream; the
        // HTTP library wraps that into errors of its own.
        let mut cause = std::error::Error::source(&error);
        while let Some(inner) = cause {
            match inner.downcast_ref::<Self>() {
                Some(Self::Argument(message)) => return Self::argument(message),
                Some(Self::Io(e)) => return io::Error::new(e.kind(), e.to_string()).into(),
                _ => cause = inner.source(),
            }
        }
        if error.is_builder() {
            return Self::argument(error.to_string());
        }
        Self::Connection(error.into())
    }
}
