//! Signs requests and sends them: what [`Client`](crate::Client) and
//! [`Admin`](crate::Admin) have in common.

use std::collections::BTreeMap;
use std::fmt;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::time::{Duration, SystemTime};

use hmac::{Hmac, KeyInit, Mac};
use reqwest::header::{AUTHORIZATION, HeaderValue};
use reqwest::{Certificate, Method, Response, Url};
use sha2::{Digest, Sha256};
use tokio::time::{sleep, timeout_at};

use crate::Error;
use crate::payload::Payload;
use crate::text::{hex, query_text};
use serde_json::json;
use crate::time::amz_date;

const ALGORITHM: &str = "AWS4-HMAC-SHA256";
const ATTEMPTS: u32 = 3;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// How long a connection may be without any data.
const SILENCE: Duration = Duration::from_secs(60);

/// A server address without a path: `https://files.example.com`.
#[derive(Clone, Debug)]
pub(crate) struct Origin {
    pub address: String,
    /// The `Host` header: with the port unless it is the usual one.
    host: String,
}

impl Origin {
    pub fn parse(address: &str, name: &str) -> Result<Self, Error> {
        // The address itself is not repeated: it may have a password in it.
        let wrong = || Error::argument(format!("{name} must be like https://files.example.com"));
        let url = Url::parse(address).map_err(|_| wrong())?;
        let plain = matches!(url.scheme(), "http" | "https")
            && url.username().is_empty()
            && url.password().is_none()
            && url.path() == "/"
            && url.query().is_none()
            && url.fragment().is_none();
        let host = url.host_str().filter(|_| plain).ok_or_else(wrong)?;
        let host = match url.port() {
            Some(port) => format!("{host}:{port}"),
            None => host.into(),
        };
        Ok(Self {
            address: format!("{}://{host}", url.scheme()),
            host,
        })
    }
}

/// One request, before it is signed. The path is percent-encoded.
pub(crate) struct Request {
    pub method: Method,
    pub path: String,
    pub query: Vec<(String, String)>,
    /// Names in lower case.
    pub headers: BTreeMap<String, String>,
    /// `None` is for requests that never have a body.
    pub payload: Option<Payload>,
    /// Sending it twice does no harm.
    pub repeat: bool,
}

impl Request {
    pub fn new(method: Method, path: String) -> Self {
        let (query, headers) = (Vec::new(), BTreeMap::new());
        Self {
            method,
            path,
            query,
            headers,
            payload: None,
            repeat: true,
        }
    }
}

#[derive(Clone)]
pub(crate) struct Connection {
    pub origin: Origin,
    region: String,
    access_key: String,
    secret_key: String,
    /// For requests without a body. Its time limit starts with the request and
    /// again with each piece of the answer.
    http: reqwest::Client,
    /// For requests with a body, which may take longer to send than that. The
    /// limit is kept by [`Connection::send_body`].
    http_for_bodies: reqwest::Client,
    silence: Duration,
}

impl fmt::Debug for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Connection")
            .field("endpoint", &self.origin.address)
            .field("region", &self.region)
            .finish_non_exhaustive()
    }
}

impl Connection {
    pub fn new(endpoint: &str, access_key: String, secret_key: String) -> Result<Self, Error> {
        Self::with_silence(endpoint, access_key, secret_key, SILENCE)
    }

    pub fn with_silence(
        endpoint: &str,
        access_key: String,
        secret_key: String,
        silence: Duration,
    ) -> Result<Self, Error> {
        if access_key.is_empty() || secret_key.is_empty() {
            return Err(Error::argument(
                "the access key and the secret key are needed",
            ));
        }
        if !access_key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(Error::argument("this is not an access key"));
        }
        let (http, http_for_bodies) = http_clients(silence, Vec::new())?;
        Ok(Self {
            origin: Origin::parse(endpoint, "endpoint")?,
            region: "us-east-1".into(),
            access_key,
            secret_key,
            http,
            http_for_bodies,
            silence,
        })
    }

    pub fn set_region(&mut self, region: String) -> Result<(), Error> {
        if region.is_empty()
            || !region
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(Error::argument("this is not a region"));
        }
        self.region = region;
        Ok(())
    }

    /// Trusts these certificates too, besides those of the system.
    pub fn trust(&mut self, pem: &[u8]) -> Result<(), Error> {
        let wrong = || Error::argument("this is not a certificate in PEM form");
        let certificates = Certificate::from_pem_bundle(pem).map_err(|_| wrong())?;
        if certificates.is_empty() {
            return Err(wrong());
        }
        (self.http, self.http_for_bodies) = http_clients(self.silence, certificates)?;
        Ok(())
    }

    /// `20260102/us-east-1/s3/aws4_request`
    fn scope(&self, date: &str) -> String {
        format!("{}/{}/s3/aws4_request", &date[..8], self.region)
    }

    fn signature(&self, date: &str, canonical_request: &str) -> String {
        let scope = self.scope(date);
        let digest = hex(&Sha256::digest(canonical_request));
        let start = format!("AWS4{}", self.secret_key).into_bytes();
        let key = scope.split('/').fold(start, |key, part| hmac(&key, part));
        hex(&hmac(
            &key,
            &format!("{ALGORITHM}\n{date}\n{scope}\n{digest}"),
        ))
    }

    /// An address that carries its own signature and ends by itself.
    pub fn link(
        &self,
        origin: &Origin,
        method: &Method,
        path: &str,
        lifetime: u64,
        mut query: Vec<(String, String)>,
        now: SystemTime,
    ) -> String {
        let date = amz_date(now);
        let credential = format!("{}/{}", self.access_key, self.scope(&date));
        for (name, value) in [
            ("X-Amz-Algorithm", ALGORITHM),
            ("X-Amz-Credential", &credential),
            ("X-Amz-Date", &date),
            ("X-Amz-Expires", &lifetime.to_string()),
            ("X-Amz-SignedHeaders", "host"),
        ] {
            query.push((name.into(), value.into()));
        }
        let query = query_text(&query);
        let Origin { address, host } = origin;
        let canonical = format!("{method}\n{path}\n{query}\nhost:{host}\n\nhost\nUNSIGNED-PAYLOAD");
        let signature = self.signature(&date, &canonical);
        format!("{address}{path}?{query}&X-Amz-Signature={signature}")
    }

    /// Sends a request until it succeeds, is refused or has failed too often.
    /// The signed fields of a browser POST upload form.
    pub(crate) fn upload_policy(
        &self,
        bucket: &str,
        key_prefix: &str,
        max_bytes: Option<u64>,
        lifetime: u64,
        content_type: Option<&str>,
        now: SystemTime,
    ) -> Vec<(String, String)> {
        let date = amz_date(now);
        let credential = format!("{}/{}", self.access_key, self.scope(&date));
        let a = amz_date(now + Duration::from_secs(lifetime));
        let expiration = format!(
            "{}-{}-{}T{}:{}:{}Z",
            &a[0..4], &a[4..6], &a[6..8], &a[9..11], &a[11..13], &a[13..15]
        );
        let mut conditions = vec![
            json!({ "bucket": bucket }),
            json!(["starts-with", "$key", key_prefix]),
        ];
        if let Some(max) = max_bytes {
            conditions.push(json!(["content-length-range", 0, max]));
        }
        if let Some(ct) = content_type {
            conditions.push(json!({ "Content-Type": ct }));
        }
        let policy = base64(
            json!({ "expiration": expiration, "conditions": conditions })
                .to_string()
                .as_bytes(),
        );
        let start = format!("AWS4{}", self.secret_key).into_bytes();
        let key = self
            .scope(&date)
            .split('/')
            .fold(start, |key, part| hmac(&key, part));
        let signature = hex(&hmac(&key, &policy));
        let mut fields = vec![
            ("key".to_string(), format!("{key_prefix}${{filename}}")),
            ("x-amz-algorithm".to_string(), ALGORITHM.to_string()),
            ("x-amz-credential".to_string(), credential),
            ("x-amz-date".to_string(), date),
            ("policy".to_string(), policy),
            ("x-amz-signature".to_string(), signature),
        ];
        if let Some(ct) = content_type {
            fields.push(("Content-Type".to_string(), ct.to_string()));
        }
        fields
    }

    pub async fn send(&self, mut request: Request) -> Result<Response, Error> {
        let query = query_text(&request.query);
        let url = self.url(&request.path, &query)?;
        let repeat = request.repeat && request.payload.as_ref().is_none_or(Payload::can_repeat);
        for attempt in 1.. {
            let last = !repeat || attempt == ATTEMPTS;
            match self.attempt(&url, &query, &mut request).await {
                Ok(answer) if answer.status().is_success() => return Ok(answer),
                Ok(answer) if last || !matches!(answer.status().as_u16(), 500 | 502..=504) => {
                    return Err(Error::from_response(&request.method, answer).await);
                }
                Err(e) if last || !matches!(e, Error::Connection(_)) => return Err(e),
                _ => sleep(pause(attempt)).await,
            }
        }
        unreachable!("the last attempt returns")
    }

    /// The address to send to. The parser of addresses rewrites what it finds
    /// unusual, and then the signature would be for another one.
    fn url(&self, path: &str, query: &str) -> Result<Url, Error> {
        let mark = if query.is_empty() { "" } else { "?" };
        let text = format!("{}{path}{mark}{query}", self.origin.address);
        match Url::parse(&text) {
            Ok(url) if url.as_str() == text && url.path() == path => Ok(url),
            _ => Err(Error::argument(format!("this path cannot be sent: {path}"))),
        }
    }

    async fn attempt(
        &self,
        url: &Url,
        query: &str,
        request: &mut Request,
    ) -> Result<Response, Error> {
        let Request {
            method,
            path,
            headers,
            payload,
            ..
        } = request;
        let empty;
        let sha256 = match payload {
            Some(payload) => &payload.sha256,
            None => {
                empty = Payload::empty();
                &empty.sha256
            }
        };
        let date = amz_date(SystemTime::now());
        headers.insert("x-amz-content-sha256".into(), sha256.clone());
        headers.insert("x-amz-date".into(), date.clone());

        // Sorted by name, as the signature wants them.
        let mut signed = BTreeMap::from([("host", self.origin.host.clone())]);
        for (name, value) in headers.iter() {
            let named = name.starts_with("x-amz-") || name.starts_with("x-noglobe-");
            if named || name == "content-type" {
                // The server sees several spaces as one when it checks this.
                let words: Vec<_> = value.split_ascii_whitespace().collect();
                signed.insert(name, words.join(" "));
            }
        }
        let names = signed.keys().copied().collect::<Vec<_>>().join(";");
        let lines: String = signed
            .iter()
            .map(|(name, value)| format!("{name}:{value}\n"))
            .collect();
        let canonical = format!("{method}\n{path}\n{query}\n{lines}\n{names}\n{sha256}");
        let authorization = format!(
            "{ALGORITHM} Credential={}/{}, SignedHeaders={names}, Signature={}",
            self.access_key,
            self.scope(&date),
            self.signature(&date, &canonical),
        );
        let mut authorization = HeaderValue::try_from(authorization)
            .map_err(|_| Error::argument("this is not an access key"))?;
        authorization.set_sensitive(true);

        let http = if payload.is_some() {
            &self.http_for_bodies
        } else {
            &self.http
        };
        let mut out = http
            .request(method.clone(), url.clone())
            .header(AUTHORIZATION, authorization);
        for (name, value) in headers.iter() {
            out = out.header(name, value);
        }
        match payload {
            Some(payload) => self.send_body(out, payload).await,
            None => Ok(out.send().await?),
        }
    }

    /// Sends a body as long as it moves.
    async fn send_body(
        &self,
        request: reqwest::RequestBuilder,
        payload: &mut Payload,
    ) -> Result<Response, Error> {
        let (body, progress) = payload.open().await?;
        let mut answer = std::pin::pin!(request.body(body).send());
        loop {
            let last = progress.last();
            match timeout_at(last + self.silence, &mut answer).await {
                Ok(answer) => return Ok(answer?),
                Err(e) if progress.last() == last => return Err(Error::Connection(e.into())),
                Err(_) => {}
            }
        }
    }
}

/// For requests without and with a body.
fn http_clients(
    silence: Duration,
    trusted: Vec<Certificate>,
) -> Result<(reqwest::Client, reqwest::Client), Error> {
    // An application may have switched compression on for all users of
    // reqwest; here the content must come as it is stored.
    let http = || {
        reqwest::Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .tls_certs_merge(trusted.clone())
            .no_gzip()
            .no_brotli()
            .no_zstd()
            .no_deflate()
    };
    Ok((http().read_timeout(silence).build()?, http().build()?))
}

fn base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b1 = chunk.get(1).copied().unwrap_or(0);
        let b2 = chunk.get(2).copied().unwrap_or(0);
        let n = (u32::from(chunk[0]) << 16) | (u32::from(b1) << 8) | u32::from(b2);
        out.push(TABLE[(n >> 18 & 63) as usize] as char);
        out.push(TABLE[(n >> 12 & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[(n >> 6 & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn hmac(key: &[u8], text: &str) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes keys of any length");
    mac.update(text.as_bytes());
    mac.finalize().into_bytes().to_vec()
}

/// About 0.2 s, then 0.6 s, so that not all clients come back at once.
fn pause(attempt: u32) -> Duration {
    let chance = (random() % 1000) as f64 / 1000.0;
    Duration::from_millis(200 * 3_u64.pow(attempt - 1)).mul_f64(0.5 + chance)
}

/// Not for secrets.
pub(crate) fn random() -> u64 {
    RandomState::new().build_hasher().finish()
}
