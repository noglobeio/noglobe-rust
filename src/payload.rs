//! What a request carries: its digest, its length and how it is sent.

use std::fs;
use std::future::poll_fn;
use std::io::{self, Read};
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, ready};

use bytes::Bytes;
use http_body::{Frame, SizeHint};
use reqwest::Body;
use sha2::{Digest, Sha256};
use tokio::time::Instant;
use tokio_util::io::ReaderStream;

use crate::Error;
use crate::text::hex;

const UNSIGNED: &str = "UNSIGNED-PAYLOAD";
/// The largest piece given to the connection at once. Each one counts as
/// progress, so it must fit through a slow line within the time limit.
const PIECE: usize = 64 << 10;
const FILE_PIECE: usize = 256 << 10;

pub(crate) struct Payload {
    source: Source,
    pub sha256: String,
}

enum Source {
    Bytes(Bytes),
    File(PathBuf, u64),
    /// Can be read once; then it is gone.
    Stream(Option<Body>, u64),
}

impl Payload {
    pub fn empty() -> Self {
        Self::small(Bytes::new())
    }

    /// Hashed on the spot: for a few kilobytes.
    pub fn small(bytes: Bytes) -> Self {
        Self {
            sha256: hex(&Sha256::digest(&bytes)),
            source: Source::Bytes(bytes),
        }
    }

    /// `size` is needed only for a stream.
    pub async fn from_body(mut body: Body, size: Option<u64>) -> Result<Self, Error> {
        if body.as_bytes().is_none() {
            let size = size.ok_or_else(|| Error::argument("a stream needs its size"))?;
            let source = Source::Stream(Some(body), size);
            return Ok(Self {
                source,
                sha256: UNSIGNED.into(),
            });
        }
        let bytes = next_piece(&mut body).await?.unwrap_or_default();
        if size.is_some_and(|size| size != bytes.len() as u64) {
            return Err(Error::argument("the data has another length than its size"));
        }
        in_background(move || Ok(Self::small(bytes))).await
    }

    pub async fn from_file(path: PathBuf) -> Result<Self, Error> {
        in_background(move || {
            let mut file = fs::File::open(&path)?;
            let (mut hash, mut size) = (Sha256::new(), 0);
            let mut buffer = vec![0; FILE_PIECE];
            loop {
                match file.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(n) => {
                        hash.update(&buffer[..n]);
                        size += n as u64;
                    }
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                    Err(e) => return Err(e),
                }
            }
            Ok(Self {
                source: Source::File(path, size),
                sha256: hex(&hash.finalize()),
            })
        })
        .await
    }

    pub fn can_repeat(&self) -> bool {
        !matches!(self.source, Source::Stream(..))
    }

    /// The body for one attempt, and a watch on how it moves.
    pub async fn open(&mut self) -> Result<(Body, Progress), Error> {
        let progress = Progress::new();
        let mut outgoing = Outgoing {
            source: None,
            left: 0,
            held: Bytes::new(),
            progress: progress.clone(),
        };
        match &mut self.source {
            Source::Bytes(bytes) => outgoing.held = bytes.clone(),
            Source::File(path, size) => {
                let file = tokio::fs::File::open(path).await?;
                let stream = ReaderStream::with_capacity(file, FILE_PIECE);
                outgoing.source = Some(Body::wrap_stream(stream));
                outgoing.left = *size;
            }
            Source::Stream(body, size) => {
                outgoing.source = body.take();
                outgoing.left = *size;
            }
        }
        if outgoing.left == 0 {
            // The connection never asks for the content of an empty body, so
            // this is the only chance to see that there is some.
            poll_fn(|cx| outgoing.poll_end(cx)).await?;
        }
        Ok((Body::wrap(outgoing), progress))
    }
}

async fn in_background<T: Send + 'static>(
    work: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> Result<T, Error> {
    Ok(tokio::task::spawn_blocking(work)
        .await
        .map_err(io::Error::other)??)
}

async fn next_piece(body: &mut Body) -> Result<Option<Bytes>, Error> {
    poll_fn(|cx| poll_piece(body, cx)).await
}

fn poll_piece(body: &mut Body, cx: &mut Context<'_>) -> Poll<Result<Option<Bytes>, Error>> {
    loop {
        return Poll::Ready(
            match ready!(http_body::Body::poll_frame(Pin::new(&mut *body), cx)) {
                None => Ok(None),
                Some(Err(e)) => Err(io::Error::other(e).into()),
                Some(Ok(frame)) => match frame.into_data() {
                    Ok(piece) => Ok(Some(piece)),
                    Err(_) => continue, // trailers
                },
            },
        );
    }
}

/// When the last piece of a body was taken to be sent.
#[derive(Clone)]
pub(crate) struct Progress(Arc<Mutex<Instant>>);

impl Progress {
    fn new() -> Self {
        Self(Arc::new(Mutex::new(Instant::now())))
    }

    pub fn last(&self) -> Instant {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn note(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Instant::now();
    }
}

/// A body that has exactly the length it promises, or fails. The last piece
/// waits until the source has ended: once it is out, the server has a complete
/// object.
struct Outgoing {
    /// `None` when it has ended.
    source: Option<Body>,
    /// What the source still has to give.
    left: u64,
    /// Read from the source and not sent yet.
    held: Bytes,
    progress: Progress,
}

impl Outgoing {
    /// Takes the next piece of the source into `held`, or notes its end.
    fn poll_source(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Error>> {
        let Some(source) = &mut self.source else {
            return Poll::Ready(Ok(()));
        };
        let Some(piece) = ready!(poll_piece(source, cx))? else {
            self.source = None;
            return Poll::Ready(match self.left {
                0 => Ok(()),
                _ => Err(Error::argument("the data is shorter than its size")),
            });
        };
        match self.left.checked_sub(piece.len() as u64) {
            None => return Poll::Ready(Err(Error::argument("the data is longer than its size"))),
            Some(left) => self.left = left,
        }
        if !piece.is_empty() {
            self.held = piece;
        }
        Poll::Ready(Ok(()))
    }

    /// Only when nothing is left to come: makes sure of that.
    fn poll_end(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Error>> {
        while self.source.is_some() {
            ready!(self.poll_source(cx))?;
        }
        Poll::Ready(Ok(()))
    }
}

impl http_body::Body for Outgoing {
    type Data = Bytes;
    type Error = Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Error>>> {
        while self.held.is_empty() && self.source.is_some() {
            ready!(self.poll_source(cx))?;
        }
        if self.left == 0 {
            ready!(self.poll_end(cx))?;
        }
        if self.held.is_empty() {
            return Poll::Ready(None);
        }
        let size = self.held.len().min(PIECE);
        let piece = self.held.split_to(size);
        self.progress.note();
        Poll::Ready(Some(Ok(Frame::data(piece))))
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::with_exact(self.held.len() as u64 + self.left)
    }
}
