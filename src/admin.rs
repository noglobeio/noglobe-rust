//! The management API. Its calls are in `calls.rs`.

use std::fmt;
use std::sync::Arc;

use reqwest::{Method, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::Error;
use crate::connection::{Connection, Request};
use crate::payload::Payload;
use crate::text::encode;

/// Administers the storage: buckets, users, access keys, policies and the
/// cluster.
///
/// Its address is the one of the console; on a single server that is the same
/// as the S3 address. What administers people or the deployment needs an access
/// key that has its own policy with the `iam:` or `admin:` actions. Other keys
/// get `AccessDenied`.
///
/// ```no_run
/// # async fn run(access_key: &str, secret_key: &str) -> Result<(), noglobe::Error> {
/// use noglobe::{Admin, CreateAccessKeyRequest, CreateBucketRequest};
///
/// let admin = Admin::new("https://console.example.com", access_key, secret_key)?;
/// admin.create_bucket(&CreateBucketRequest { name: "statements".into(), ..Default::default() }).await?;
/// let key = admin.create_access_key("billing", &CreateAccessKeyRequest::default()).await?;
/// println!("{}", key.access_key_id);
/// # Ok(()) }
/// ```
#[derive(Clone)]
pub struct Admin {
    connection: Arc<Connection>,
}

impl fmt::Debug for Admin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Admin").field(&self.connection).finish()
    }
}

impl Admin {
    /// `endpoint` is the address of the console, for example
    /// `https://console.example.com`. Nothing is sent yet.
    pub fn new(
        endpoint: &str,
        access_key: impl Into<String>,
        secret_key: impl Into<String>,
    ) -> Result<Self, Error> {
        let connection = Connection::new(endpoint, access_key.into(), secret_key.into())?;
        Ok(Self {
            connection: Arc::new(connection),
        })
    }

    /// The region of the server, if it is not `us-east-1`.
    pub fn with_region(mut self, region: impl Into<String>) -> Result<Self, Error> {
        Arc::make_mut(&mut self.connection).set_region(region.into())?;
        Ok(self)
    }

    /// Also trusts these certificates, the content of a PEM file: for a server whose
    /// certificate comes from your own authority. What the system trusts is
    /// trusted anyway.
    ///
    /// ```no_run
    /// # fn run(access_key: &str, secret_key: &str) -> Result<(), noglobe::Error> {
    /// # use noglobe::Admin;
    /// let admin = Admin::new("https://console.internal", access_key, secret_key)?
    ///     .with_ca_certificates(std::fs::read("/etc/ssl/our-ca.pem")?)?;
    /// # Ok(()) }
    /// ```
    pub fn with_ca_certificates(mut self, pem: impl AsRef<[u8]>) -> Result<Self, Error> {
        Arc::make_mut(&mut self.connection).trust(pem.as_ref())?;
        Ok(self)
    }

    /// Any call of the management API, for what has no method here. The path
    /// starts after `/_noglobe/v1`; names in it must be percent-encoded. An
    /// answer without content is [`Value::Null`].
    ///
    /// ```no_run
    /// # async fn run(admin: noglobe::Admin) -> Result<(), noglobe::Error> {
    /// use noglobe::Method;
    ///
    /// let answer = admin.request(Method::GET, "/buckets", &[], None).await?;
    /// println!("{}", answer["buckets"]);
    /// # Ok(()) }
    /// ```
    pub async fn request(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<Value, Error> {
        let query: Vec<_> = query
            .iter()
            .map(|(k, v)| (*k, Some((*v).to_string())))
            .collect();
        self.call(method, path, &query, body).await
    }

    pub(crate) async fn call<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, Option<String>)],
        body: Option<&impl Serialize>,
    ) -> Result<T, Error> {
        let answer = self.send(method, path, query, body).await?.bytes().await?;
        let json = if answer.is_empty() {
            b"null"
        } else {
            &answer[..]
        };
        serde_json::from_slice(json).map_err(|e| Error::Answer(e.to_string()))
    }

    pub(crate) async fn call_empty(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, Option<String>)],
        body: Option<&impl Serialize>,
    ) -> Result<(), Error> {
        self.send(method, path, query, body).await.map(drop)
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, Option<String>)],
        body: Option<&impl Serialize>,
    ) -> Result<Response, Error> {
        if !path.starts_with('/') || path.ends_with('/') || path.contains("//") {
            return Err(Error::argument(format!(
                "a name in the path is missing: {path}"
            )));
        }
        let mut request = Request::new(method, format!("/_noglobe/v1{path}"));
        request.repeat = request.method == Method::GET;
        for (name, value) in query {
            if let Some(value) = value {
                request.query.push(((*name).to_string(), value.clone()));
            }
        }
        if let Some(body) = body {
            let json = serde_json::to_vec(body).map_err(|e| Error::argument(e.to_string()))?;
            request.payload = Some(Payload::small(json.into()));
            request
                .headers
                .insert("content-type".into(), "application/json".into());
        }
        self.connection.send(request).await
    }
}

/// Puts names into the places of a path: `/iam/users/{name}`.
pub(crate) fn path(template: &str, names: &[&str]) -> String {
    let mut names = names.iter();
    let parts = template.split('/').map(|part| match part.starts_with('{') {
        true => names.next().map(|name| encode(name)).unwrap_or_default(),
        false => part.into(),
    });
    parts.collect::<Vec<_>>().join("/")
}
