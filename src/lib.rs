//! Client for the management API of noglobe. For objects, use an S3 SDK with
//! the settings from [`Client::s3_settings`].
//!
//! ```no_run
//! # async fn run() -> Result<(), noglobe_client::Error> {
//! use noglobe_client::{Client, CreateBucketRequest, SecondFactor};
//! let c = Client::new("https://storage.example.com")?;
//! c.login("root", "password", Some(&SecondFactor::Secret("JBSWY3DP".into()))).await?;
//! c.create_bucket(&CreateBucketRequest { name: "backups".into(), ..Default::default() }).await?;
//! # Ok(()) }
//! ```
#![forbid(unsafe_code)]

mod calls;

use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub use calls::*;
use hmac::{Hmac, Mac};
use reqwest::header::{CONTENT_TYPE, COOKIE, ORIGIN, SET_COOKIE};
use reqwest::{Method, Response, Url};
use serde::de::DeserializeOwned;
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The server refused the call. `code` is stable, e.g. `AccessDenied`.
    #[error("{message} ({code}, HTTP {status})")]
    Refused {
        status: u16,
        code: String,
        message: String,
    },
    #[error(transparent)]
    Transport(#[from] reqwest::Error),
    #[error("unexpected answer: {0}")]
    Answer(#[from] serde_json::Error),
    #[error("not a server address: {0}")]
    Address(String),
    #[error("the TOTP secret is not base32")]
    Secret,
}

impl Error {
    /// Code of a refusal.
    #[must_use]
    pub fn code(&self) -> Option<&str> {
        match self {
            Self::Refused { code, .. } => Some(code),
            _ => None,
        }
    }
}

/// Proof of the second factor when signing in.
#[derive(Clone)]
pub enum SecondFactor {
    /// Computes the code from the TOTP secret.
    Secret(String),
    Code(String),
    RecoveryCode(String),
}

/// What an S3 SDK needs to know. Addressing must be by path.
#[derive(Clone)]
pub struct S3Settings {
    pub endpoint: String,
    pub region: String,
    pub access_key_id: String,
    pub secret_access_key: String,
}

#[derive(Default)]
struct SignedIn {
    cookie: Option<String>,
    csrf: Option<String>,
}

pub struct Client {
    origin: String,
    http: reqwest::Client,
    session: Mutex<SignedIn>,
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client").field("origin", &self.origin).finish_non_exhaustive()
    }
}

/// The TOTP code for a secret in base32 at a time.
pub fn totp(secret: &str, at: SystemTime) -> Result<String, Error> {
    let (mut key, mut bits, mut have) = (Vec::new(), 0u32, 0);
    for c in secret.bytes().filter(|c| !b" -=".contains(c)) {
        let v = match c.to_ascii_uppercase() {
            c @ b'A'..=b'Z' => c - b'A',
            c @ b'2'..=b'7' => c - b'2' + 26,
            _ => return Err(Error::Secret),
        };
        bits = (bits << 5 | u32::from(v)) & 0xfff;
        have += 5;
        if have >= 8 {
            have -= 8;
            key.push((bits >> have) as u8);
        }
    }
    let step = at.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() / 30;
    let mut mac = Hmac::<sha1::Sha1>::new_from_slice(&key).map_err(|_| Error::Secret)?;
    mac.update(&step.to_be_bytes());
    let h = mac.finalize().into_bytes();
    let at = usize::from(h[19] & 15);
    let n = u32::from_be_bytes([h[at], h[at + 1], h[at + 2], h[at + 3]]) & 0x7fff_ffff;
    Ok(format!("{:06}", n % 1_000_000))
}

/// Put `values` into the places of a path.
pub(crate) fn path(template: &str, values: &[&str]) -> String {
    let (mut out, mut rest) = (String::new(), template);
    for v in values {
        let (Some(from), Some(to)) = (rest.find('{'), rest.find('}')) else {
            break;
        };
        out.push_str(&rest[..from]);
        for b in v.bytes() {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                out.push(char::from(b));
            } else {
                out.push_str(&format!("%{b:02X}"));
            }
        }
        rest = &rest[to + 1..];
    }
    out + rest
}

type Query<'a> = &'a [(&'a str, Option<String>)];

impl Client {
    /// `address` is for example `https://storage.example.com`.
    pub fn new(address: &str) -> Result<Self, Error> {
        let http = reqwest::Client::builder().connect_timeout(Duration::from_secs(10));
        Self::with_http(address, http)
    }

    /// With settings of your own, e.g. another certificate authority.
    pub fn with_http(address: &str, http: reqwest::ClientBuilder) -> Result<Self, Error> {
        let url = Url::parse(address).map_err(|_| Error::Address(address.into()))?;
        if !matches!(url.scheme(), "http" | "https") || !url.has_host() {
            return Err(Error::Address(address.into()));
        }
        // The API never redirects; following one could give away the session.
        let http = http.redirect(reqwest::redirect::Policy::none()).build()?;
        Ok(Self {
            origin: url.origin().ascii_serialization(),
            http,
            session: Mutex::default(),
        })
    }

    /// Sign in. `mfa` is needed if the account has a second factor.
    pub async fn login(&self, user: &str, password: &str, mfa: Option<&SecondFactor>) -> Result<Session, Error> {
        let body = serde_json::json!({ "user": user, "password": password });
        let s: Session = self.call(Method::POST, "/auth/login", &[], Some(&body)).await?;
        if s.status != "mfa_required" {
            return Ok(s);
        }
        let body = match mfa {
            Some(SecondFactor::Secret(s)) => serde_json::json!({ "code": totp(s, SystemTime::now())? }),
            Some(SecondFactor::Code(c)) => serde_json::json!({ "code": c }),
            Some(SecondFactor::RecoveryCode(c)) => serde_json::json!({ "recovery_code": c }),
            None => {
                return Err(Error::Refused {
                    status: 401,
                    code: "MfaRequired".into(),
                    message: "this account needs a second factor".into(),
                });
            }
        };
        self.call(Method::POST, "/auth/mfa", &[], Some(&body)).await
    }

    pub async fn logout(&self) -> Result<(), Error> {
        self.call_empty(Method::POST, "/auth/logout", &[], Some(&serde_json::json!({}))).await?;
        self.with_session(|s| *s = SignedIn::default());
        Ok(())
    }

    /// Settings for an S3 SDK with this access key.
    #[must_use]
    pub fn s3_settings(&self, key: &NewAccessKey, region: &str) -> S3Settings {
        S3Settings {
            endpoint: self.origin.clone(),
            region: region.into(),
            access_key_id: key.access_key_id.clone(),
            secret_access_key: key.secret_key.clone(),
        }
    }

    fn with_session<T>(&self, f: impl FnOnce(&mut SignedIn) -> T) -> T {
        f(&mut self.session.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
    }

    async fn send(&self, method: Method, path: &str, query: Query<'_>, body: Option<(reqwest::Body, &str)>) -> Result<Response, Error> {
        let address = format!("{}/_noglobe/v1{path}", self.origin);
        let mut url = Url::parse(&address).map_err(|_| Error::Address(address))?;
        for (k, v) in query {
            if let Some(v) = v {
                url.query_pairs_mut().append_pair(k, v);
            }
        }
        let reads = method == Method::GET;
        let mut r = self.http.request(method, url).header(ORIGIN, &self.origin);
        let (cookie, csrf) = self.with_session(|s| (s.cookie.clone(), s.csrf.clone()));
        if let Some(c) = cookie {
            r = r.header(COOKIE, c);
        }
        if let Some(c) = csrf.filter(|_| !reads) {
            r = r.header("x-csrf-token", c);
        }
        if let Some((b, kind)) = body {
            r = r.header(CONTENT_TYPE, kind).body(b);
        }
        let a = r.send().await?;
        let cookie = a.headers().get(SET_COOKIE).and_then(|v| v.to_str().ok());
        if let Some(c) = cookie.and_then(|v| v.split(';').next()) {
            self.with_session(|s| s.cookie = Some(c.into()));
        }
        if a.status().is_success() {
            return Ok(a);
        }
        #[derive(serde::Deserialize)]
        struct Refusal {
            error: String,
            message: String,
        }
        let (status, text) = (a.status().as_u16(), a.text().await?);
        let r = serde_json::from_str(&text).unwrap_or_else(|_| Refusal {
            error: "Unknown".into(),
            message: text.chars().take(200).collect(),
        });
        Err(Error::Refused {
            status,
            code: r.error,
            message: r.message,
        })
    }

    async fn text(&self, a: Response) -> Result<String, Error> {
        #[derive(serde::Deserialize)]
        struct Token {
            csrf_token: String,
        }
        let text = a.text().await?;
        if let Ok(t) = serde_json::from_str::<Token>(&text) {
            self.with_session(|s| s.csrf = Some(t.csrf_token));
        }
        Ok(text)
    }

    /// Any call of the API that answers with JSON; the named methods use this.
    pub async fn call<T: DeserializeOwned>(&self, method: Method, path: &str, query: Query<'_>, body: Option<&impl Serialize>) -> Result<T, Error> {
        let a = self.send(method, path, query, json(body)?).await?;
        Ok(serde_json::from_str(&self.text(a).await?)?)
    }

    /// Any call of the API whose answer does not matter.
    pub async fn call_empty(&self, method: Method, path: &str, query: Query<'_>, body: Option<&impl Serialize>) -> Result<(), Error> {
        let a = self.send(method, path, query, json(body)?).await?;
        self.text(a).await.map(|_| ())
    }

    async fn upload<T: DeserializeOwned>(&self, method: Method, path: &str, query: Query<'_>, data: reqwest::Body) -> Result<T, Error> {
        let body = Some((data, "application/octet-stream"));
        let a = self.send(method, path, query, body).await?;
        Ok(serde_json::from_str(&self.text(a).await?)?)
    }

    async fn stream(&self, method: Method, path: &str, query: Query<'_>) -> Result<Response, Error> {
        self.send(method, path, query, None).await
    }
}

fn json(body: Option<&impl Serialize>) -> Result<Option<(reqwest::Body, &'static str)>, Error> {
    let b = body.map(serde_json::to_vec).transpose()?;
    Ok(b.map(|b| (b.into(), "application/json")))
}
