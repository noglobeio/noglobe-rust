//! Files and links.

use std::collections::{BTreeMap, VecDeque};
use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use reqwest::header::HeaderMap;
use reqwest::{Body, Method, Response};
use tokio::io::AsyncWriteExt;

use crate::Error;
use crate::connection::{Connection, Origin, Request, random};
use crate::payload::Payload;
use crate::text::{decode, encode, xml_value};
use crate::time::{from_http, from_iso, from_unix};

const DAY: u64 = 86_400;

/// Stores files and makes links to them.
///
/// It can be cloned cheaply and used from many tasks at the same time.
///
/// ```no_run
/// # async fn run(access_key: &str, secret_key: &str) -> Result<(), noglobe::Error> {
/// use noglobe::{Client, UploadOptions};
///
/// let storage = Client::new("https://files.example.com", access_key, secret_key)?;
/// storage.upload("notes", "todo.txt", "buy milk", UploadOptions::default()).await?;
/// let text = storage.download("notes", "todo.txt").await?.text().await?;
/// # Ok(()) }
/// ```
#[derive(Clone)]
pub struct Client {
    connection: Arc<Connection>,
    public: Option<Origin>,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let public = self.public.as_ref().map(|o| &o.address);
        f.debug_struct("Client")
            .field("connection", &self.connection)
            .field("public_endpoint", &public)
            .finish()
    }
}

/// How to store a file. The default takes the content type from the ending of
/// the key, keeps the file until somebody deletes it and replaces an older one.
///
/// ```
/// # use std::time::Duration;
/// # use noglobe::UploadOptions;
/// let options = UploadOptions::default()
///     .expires_in(Duration::from_secs(90 * 86_400))
///     .metadata("customer", "1842")
///     .overwrite(false);
/// ```
#[derive(Clone, Debug, Default)]
pub struct UploadOptions {
    content_type: Option<String>,
    metadata: Vec<(String, String)>,
    expires_in: Option<Duration>,
    keep_existing: bool,
    size: Option<u64>,
}

impl UploadOptions {
    /// The type that browsers are told, for example `application/pdf`.
    #[must_use]
    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }

    /// Something to remember with the file; may be called several times. The
    /// name has letters, digits and `-`, and comes back in lower case. The
    /// value is plain ASCII text.
    #[must_use]
    pub fn metadata(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.push((name.into(), value.into()));
        self
    }

    /// The server deletes the file after this time: 60 seconds to 3650 days,
    /// in whole seconds.
    #[must_use]
    pub fn expires_in(mut self, time: Duration) -> Self {
        self.expires_in = Some(time);
        self
    }

    /// With `false`, an upload fails with the code `PreconditionFailed` if the
    /// key exists already.
    #[must_use]
    pub fn overwrite(mut self, overwrite: bool) -> Self {
        self.keep_existing = !overwrite;
        self
    }

    /// The length in bytes. Only a stream needs it.
    #[must_use]
    pub fn size(mut self, size: u64) -> Self {
        self.size = Some(size);
        self
    }
}

/// What a link does.
#[derive(Clone, Debug, Default)]
pub struct LinkOptions {
    download_as: Option<String>,
}

impl LinkOptions {
    /// The browser saves the file under this name instead of showing it.
    #[must_use]
    pub fn download_as(mut self, name: impl Into<String>) -> Self {
        self.download_as = Some(name.into());
        self
    }
}

/// A file that was stored.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Uploaded {
    /// Changes with the content.
    pub etag: String,
    /// If the bucket keeps versions.
    pub version_id: Option<String>,
    /// When the server deletes the file.
    pub expires_at: Option<SystemTime>,
}

/// What the server knows about a file.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ObjectInfo {
    /// Length in bytes.
    pub size: u64,
    /// For example `application/pdf`.
    pub content_type: String,
    /// Changes with the content.
    pub etag: String,
    /// When it was stored.
    pub last_modified: SystemTime,
    /// If the bucket keeps versions.
    pub version_id: Option<String>,
    /// When the server deletes the file.
    pub expires_at: Option<SystemTime>,
    /// What was given to [`UploadOptions::metadata`]; names in lower case.
    pub metadata: BTreeMap<String, String>,
}

/// A file in a [`List`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ListedObject {
    /// Its name in the bucket.
    pub key: String,
    /// Length in bytes.
    pub size: u64,
    /// Changes with the content.
    pub etag: String,
    /// When it was stored.
    pub last_modified: SystemTime,
}

impl Client {
    /// `endpoint` is the S3 address of the server, for example
    /// `https://files.example.com`. Nothing is sent yet.
    pub fn new(
        endpoint: &str,
        access_key: impl Into<String>,
        secret_key: impl Into<String>,
    ) -> Result<Self, Error> {
        let connection = Connection::new(endpoint, access_key.into(), secret_key.into())?;
        Ok(Self {
            connection: Arc::new(connection),
            public: None,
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
    /// # use noglobe::Client;
    /// let storage = Client::new("https://files.internal", access_key, secret_key)?
    ///     .with_ca_certificates(std::fs::read("/etc/ssl/our-ca.pem")?)?;
    /// # Ok(()) }
    /// ```
    pub fn with_ca_certificates(mut self, pem: impl AsRef<[u8]>) -> Result<Self, Error> {
        Arc::make_mut(&mut self.connection).trust(pem.as_ref())?;
        Ok(self)
    }

    /// The address in links, if people reach the server under another one than
    /// this application does.
    pub fn with_public_endpoint(mut self, endpoint: &str) -> Result<Self, Error> {
        self.public = Some(Origin::parse(endpoint, "public_endpoint")?);
        Ok(self)
    }

    /// Stores bytes, text or a stream, at most 5 GiB.
    ///
    /// A stream is a [`Body`] made with [`Body::wrap_stream`] and needs
    /// [`UploadOptions::size`]. If it breaks or has another length, nothing is
    /// stored. Because it can be read only once, a stream is not sent again
    /// after a broken connection.
    pub async fn upload(
        &self,
        bucket: &str,
        key: &str,
        data: impl Into<Body>,
        options: UploadOptions,
    ) -> Result<Uploaded, Error> {
        let request = upload_request(bucket, key, &options)?;
        let payload = Payload::from_body(data.into(), options.size).await?;
        self.store(request, payload).await
    }

    /// Stores a file of this computer, at most 5 GiB. It is read once for its
    /// digest and once to send it.
    pub async fn upload_file(
        &self,
        bucket: &str,
        key: &str,
        path: impl AsRef<Path>,
        options: UploadOptions,
    ) -> Result<Uploaded, Error> {
        let request = upload_request(bucket, key, &options)?;
        let payload = Payload::from_file(path.as_ref().into()).await?;
        self.store(request, payload).await
    }

    async fn store(&self, mut request: Request, payload: Payload) -> Result<Uploaded, Error> {
        request.payload = Some(payload);
        let answer = self.connection.send(request).await?;
        let headers = answer.headers();
        Ok(Uploaded {
            etag: needed(headers, "etag")?,
            version_id: header(headers, "x-amz-version-id"),
            expires_at: expires_at(headers),
        })
    }

    /// The content of a file.
    ///
    /// Read it with [`Response::bytes`] or [`Response::text`], or piece by
    /// piece with [`Response::chunk`] or [`Response::bytes_stream`]. Reading
    /// fails if the connection breaks before the end.
    ///
    /// ```no_run
    /// # async fn run(storage: noglobe::Client) -> Result<(), noglobe::Error> {
    /// let mut film = storage.download("films", "holiday.mp4").await?;
    /// let mut size = 0;
    /// while let Some(piece) = film.chunk().await? {
    ///     size += piece.len();
    /// }
    /// # Ok(()) }
    /// ```
    pub async fn download(&self, bucket: &str, key: &str) -> Result<Response, Error> {
        self.connection
            .send(Request::new(Method::GET, object_path(bucket, key)?))
            .await
    }

    /// Downloads into a file, which appears only when it is complete. An older
    /// file at this place is replaced then.
    pub async fn download_file(
        &self,
        bucket: &str,
        key: &str,
        path: impl AsRef<Path>,
    ) -> Result<(), Error> {
        let path = path.as_ref();
        let mut answer = self.download(bucket, key).await?;
        let size: u64 = number(answer.headers(), "content-length")?;

        let (part, mut file) = PartFile::create(path).await?;
        let mut written = 0;
        while let Some(piece) = answer.chunk().await? {
            file.write_all(&piece).await?;
            written += piece.len() as u64;
        }
        if written != size {
            return Err(Error::Connection("the download is not complete".into()));
        }
        file.flush().await?;
        file.sync_all().await?;
        drop(file.into_std().await);
        part.finish(path).await
    }

    /// Size, type, times and metadata of a file.
    pub async fn get_info(&self, bucket: &str, key: &str) -> Result<ObjectInfo, Error> {
        let answer = self.head(bucket, key).await?;
        let headers = answer.headers();
        let metadata = headers.iter().filter_map(|(name, value)| {
            let name = name.as_str().strip_prefix("x-amz-meta-")?;
            Some((
                name.into(),
                String::from_utf8_lossy(value.as_bytes()).into_owned(),
            ))
        });
        let last_modified = needed(headers, "last-modified")?;
        Ok(ObjectInfo {
            size: number(headers, "content-length")?,
            content_type: header(headers, "content-type").unwrap_or_default(),
            etag: needed(headers, "etag")?,
            last_modified: from_http(&last_modified).ok_or_else(|| unexpected("last-modified"))?,
            version_id: header(headers, "x-amz-version-id"),
            expires_at: expires_at(headers),
            metadata: metadata.collect(),
        })
    }

    /// Whether there is such a file. Anything but a clear answer is an error.
    pub async fn exists(&self, bucket: &str, key: &str) -> Result<bool, Error> {
        match self.head(bucket, key).await {
            Ok(_) => Ok(true),
            Err(Error::Refused { status: 404, .. }) => Ok(false),
            Err(e) => Err(e),
        }
    }

    async fn head(&self, bucket: &str, key: &str) -> Result<Response, Error> {
        self.connection
            .send(Request::new(Method::HEAD, object_path(bucket, key)?))
            .await
    }

    /// Deletes a file. Also succeeds if there is none.
    pub async fn delete(&self, bucket: &str, key: &str) -> Result<(), Error> {
        let request = Request::new(Method::DELETE, object_path(bucket, key)?);
        self.connection.send(request).await.map(drop)
    }

    /// All files whose key starts with `prefix`; an empty one lists the whole
    /// bucket. The pages are fetched when they are needed.
    ///
    /// ```no_run
    /// # async fn run(storage: noglobe::Client) -> Result<(), noglobe::Error> {
    /// let mut files = storage.list("photos", "2026/");
    /// while let Some(file) = files.next().await? {
    ///     println!("{} {}", file.key, file.size);
    /// }
    /// # Ok(()) }
    /// ```
    pub fn list(&self, bucket: impl Into<String>, prefix: impl Into<String>) -> List {
        List {
            connection: self.connection.clone(),
            bucket: bucket.into(),
            prefix: prefix.into(),
            page: VecDeque::new(),
            next: Next::First,
        }
    }

    /// A link that anybody who has it can open until it ends: after 1 second
    /// to 366 days, in whole seconds. It is computed without asking the server.
    pub fn create_link(
        &self,
        bucket: &str,
        key: &str,
        expires_in: Duration,
        options: LinkOptions,
    ) -> Result<String, Error> {
        self.link_at(bucket, key, expires_in, options, SystemTime::now())
    }

    fn link_at(
        &self,
        bucket: &str,
        key: &str,
        expires_in: Duration,
        options: LinkOptions,
        now: SystemTime,
    ) -> Result<String, Error> {
        let path = object_path(bucket, key)?;
        let lifetime = seconds(expires_in, 1, 366 * DAY)?;
        let query = options.download_as.map(|name| {
            let value = disposition(&name);
            ("response-content-disposition".to_string(), value)
        });
        let query = query.into_iter().collect();
        Ok(self
            .connection
            .link(self.public(), &Method::GET, &path, lifetime, query, now))
    }

    /// A signed HTML form for a browser to POST a file straight to `bucket`,
    /// without the access key reaching the browser. Unlike
    /// [`create_upload_link`](Self::create_upload_link) it carries a POST
    /// policy that limits the key prefix, the size and the content type. It
    /// does not ask the server.
    pub fn create_upload_form(
        &self,
        bucket: &str,
        options: &UploadFormOptions,
    ) -> Result<UploadForm, Error> {
        self.upload_form_at(bucket, options, SystemTime::now())
    }

    fn upload_form_at(
        &self,
        bucket: &str,
        options: &UploadFormOptions,
        now: SystemTime,
    ) -> Result<UploadForm, Error> {
        let path = bucket_path(bucket)?;
        let lifetime = seconds(
            options.expires_in.unwrap_or(Duration::from_secs(3600)),
            1,
            7 * DAY,
        )?;
        let fields = self.connection.upload_policy(
            bucket,
            &options.key_prefix,
            options.max_bytes,
            lifetime,
            options.content_type.as_deref(),
            now,
        );
        Ok(UploadForm {
            url: format!("{}{}", self.public().address, path),
            fields,
        })
    }

    /// A link that takes a `PUT` with the content, for example from a
    /// browser. It ends after 1 second to 7 days; until then every `PUT`
    /// replaces the file.
    pub fn create_upload_link(
        &self,
        bucket: &str,
        key: &str,
        expires_in: Duration,
    ) -> Result<String, Error> {
        let path = object_path(bucket, key)?;
        let lifetime = seconds(expires_in, 1, 7 * DAY)?;
        let (origin, now) = (self.public(), SystemTime::now());
        Ok(self
            .connection
            .link(origin, &Method::PUT, &path, lifetime, Vec::new(), now))
    }

    fn public(&self) -> &Origin {
        self.public.as_ref().unwrap_or(&self.connection.origin)
    }
}

/// The files that [`Client::list`] finds.
#[derive(Debug)]
#[must_use = "nothing is asked before `next` is called"]
pub struct List {
    connection: Arc<Connection>,
    bucket: String,
    prefix: String,
    page: VecDeque<ListedObject>,
    next: Next,
}

/// The page to fetch.
#[derive(Debug)]
enum Next {
    First,
    After(String),
    None,
}

impl List {
    /// The next file, or `None` after the last one. After an error it can be
    /// called again and goes on at the same place.
    pub async fn next(&mut self) -> Result<Option<ListedObject>, Error> {
        loop {
            if let Some(object) = self.page.pop_front() {
                return Ok(Some(object));
            }
            let token = match &self.next {
                Next::First => None,
                Next::After(token) => Some(token.clone()),
                Next::None => return Ok(None),
            };
            self.fetch(token).await?;
        }
    }

    async fn fetch(&mut self, token: Option<String>) -> Result<(), Error> {
        let mut request = Request::new(Method::GET, bucket_path(&self.bucket)?);
        let fixed = [
            ("encoding-type", "url"),
            ("list-type", "2"),
            ("max-keys", "1000"),
        ];
        let fixed = fixed.map(|(name, value)| (name.to_string(), value.to_string()));
        request.query.extend(fixed);
        request.query.push(("prefix".into(), self.prefix.clone()));
        request
            .query
            .extend(token.map(|token| ("continuation-token".to_string(), token)));

        let xml = self.connection.send(request).await?.text().await?;
        if !xml.contains("<ListBucketResult") {
            return Err(Error::Answer("this is not a list of files".into()));
        }
        let entries = xml.split("<Contents>").skip(1);
        let page = entries.map(|entry| listed(entry).ok_or_else(|| unexpected("list")));
        let page = page.collect::<Result<_, _>>()?;
        self.next = if xml_value(&xml, "IsTruncated").as_deref() == Some("true") {
            let token = xml_value(&xml, "NextContinuationToken");
            Next::After(token.ok_or_else(|| unexpected("NextContinuationToken"))?)
        } else {
            Next::None
        };
        self.page = page;
        Ok(())
    }
}

fn listed(entry: &str) -> Option<ListedObject> {
    Some(ListedObject {
        key: decode(&xml_value(entry, "Key")?),
        size: xml_value(entry, "Size")?.parse().ok()?,
        etag: xml_value(entry, "ETag")?,
        last_modified: from_iso(&xml_value(entry, "LastModified")?)?,
    })
}

/// A download that is not complete. It is removed unless it is finished, also
/// when the download is cancelled.
struct PartFile(Option<PathBuf>);

impl PartFile {
    /// Beside its final place, so that it can be renamed.
    async fn create(path: &Path) -> Result<(Self, tokio::fs::File), Error> {
        let mut part = OsString::from(path);
        part.push(format!(".{:016x}.part", random()));
        let part = PathBuf::from(part);
        let guard = Self(Some(part.clone()));
        let mut options = tokio::fs::OpenOptions::new();
        let file = options.write(true).create_new(true).open(part).await?;
        Ok((guard, file))
    }

    async fn finish(mut self, path: &Path) -> Result<(), Error> {
        if let Some(part) = &self.0 {
            tokio::fs::rename(part, path).await?;
            self.0 = None;
        }
        Ok(())
    }
}

impl Drop for PartFile {
    fn drop(&mut self) {
        if let Some(part) = &self.0 {
            // Nobody is left to hear about a failure.
            let _ = std::fs::remove_file(part);
        }
    }
}

fn upload_request(bucket: &str, key: &str, options: &UploadOptions) -> Result<Request, Error> {
    let mut request = Request::new(Method::PUT, object_path(bucket, key)?);
    let content_type = options
        .content_type
        .as_deref()
        .unwrap_or_else(|| type_of(key));
    if content_type.is_empty() || !is_plain(content_type) {
        return Err(Error::argument("this is not a content type"));
    }
    request
        .headers
        .insert("content-type".into(), content_type.into());
    for (name, value) in &options.metadata {
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            let message = format!("metadata: {name:?} is not a name of letters, digits and -");
            return Err(Error::Argument(message));
        }
        if !is_plain(value) {
            let message = format!("metadata: the value of {name:?} is not plain ASCII text");
            return Err(Error::Argument(message));
        }
        request
            .headers
            .insert(format!("x-amz-meta-{}", name.to_lowercase()), value.clone());
    }
    if let Some(time) = options.expires_in {
        let time = seconds(time, 60, 3650 * DAY)?;
        request
            .headers
            .insert("x-noglobe-expires-in".into(), time.to_string());
    }
    if options.keep_existing {
        // A second attempt would find what the first one stored.
        request.headers.insert("if-none-match".into(), "*".into());
        request.repeat = false;
    }
    Ok(request)
}

/// Visible ASCII with spaces only inside.
fn is_plain(text: &str) -> bool {
    text.trim_matches(' ') == text && text.bytes().all(|b| b == b' ' || b.is_ascii_graphic())
}

fn bucket_path(bucket: &str) -> Result<String, Error> {
    let small = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    let good = bucket.len() > 1
        && small(bucket.as_bytes()[0])
        && bucket.bytes().all(|b| small(b) || b == b'.' || b == b'-');
    if !good {
        return Err(Error::argument("this is not a bucket name"));
    }
    Ok(format!("/{bucket}"))
}

/// Options for [`Client::create_upload_form`].
#[derive(Debug, Default, Clone)]
pub struct UploadFormOptions {
    /// The allowed key prefix; the stored key is this followed by the uploaded
    /// file's name in place of `${filename}`.
    pub key_prefix: String,
    /// The largest upload in bytes, if any.
    pub max_bytes: Option<u64>,
    /// How long the form is valid, 1 second to 7 days; one hour by default.
    pub expires_in: Option<Duration>,
    /// The required `Content-Type`, if any.
    pub content_type: Option<String>,
}

/// A signed browser upload form; see [`Client::create_upload_form`].
#[derive(Debug, Clone)]
pub struct UploadForm {
    /// The form action, for `<form method=post enctype=multipart/form-data>`.
    pub url: String,
    /// The hidden inputs; render `<input type=file name=file>` after them.
    pub fields: Vec<(String, String)>,
}

fn object_path(bucket: &str, key: &str) -> Result<String, Error> {
    let mut path = bucket_path(bucket)?;
    if key.is_empty() {
        return Err(Error::argument("the key is empty"));
    }
    for part in key.split('/') {
        if part == "." || part == ".." {
            return Err(Error::argument(
                "a key cannot have \".\" or \"..\" between slashes",
            ));
        }
        path.push('/');
        path.push_str(&encode(part));
    }
    Ok(path)
}

fn seconds(time: Duration, least: u64, most: u64) -> Result<u64, Error> {
    let seconds = time.as_secs();
    if (least..=most).contains(&seconds) {
        return Ok(seconds);
    }
    Err(Error::Argument(format!(
        "expires_in must be {least} to {most} seconds"
    )))
}

fn disposition(name: &str) -> String {
    let ascii: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || " ._-".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!(
        "attachment; filename=\"{ascii}\"; filename*=UTF-8''{}",
        encode(name)
    )
}

fn type_of(key: &str) -> &'static str {
    let name = key.rsplit('/').next().unwrap_or(key);
    let ending = name
        .rsplit_once('.')
        .map(|(_, ending)| ending.to_ascii_lowercase());
    match ending.as_deref().unwrap_or_default() {
        "pdf" => "application/pdf",
        "txt" => "text/plain; charset=utf-8",
        "csv" => "text/csv; charset=utf-8",
        "html" => "text/html; charset=utf-8",
        "json" => "application/json",
        "xml" => "application/xml",
        "zip" => "application/zip",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "mp4" => "video/mp4",
        "mp3" => "audio/mpeg",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        _ => "application/octet-stream",
    }
}

fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    Some(headers.get(name)?.to_str().ok()?.into())
}

fn needed(headers: &HeaderMap, name: &str) -> Result<String, Error> {
    header(headers, name).ok_or_else(|| unexpected(name))
}

fn number(headers: &HeaderMap, name: &str) -> Result<u64, Error> {
    needed(headers, name)?.parse().map_err(|_| unexpected(name))
}

fn expires_at(headers: &HeaderMap) -> Option<SystemTime> {
    from_unix(header(headers, "x-noglobe-expires-at")?.parse().ok()?)
}

fn unexpected(what: &str) -> Error {
    Error::Answer(format!("{what} is missing or wrong"))
}

#[cfg(test)]
#[path = "client_tests.rs"]
mod tests;
