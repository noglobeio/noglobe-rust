# Send a file to a customer

A company makes a statement for each customer every month. The customer gets a link by mail and
opens the PDF without an account. The file is deleted after 90 days, the link ends after 30.

There are two programs here: a [web application](#a-web-application-with-axum) with axum, and a
[job](#a-job-that-mails-all-statements) that runs once a month.

## Before you start

- Make a private bucket `statements` and a key for it, as in [Getting started](Getting-started.md).
  It needs **Store files**, **Read files and create links to them** and **List all files**. As a
  policy:

  ```json
  {
    "Version": "2012-10-17",
    "Statement": [
      { "Effect": "Allow", "Action": ["s3:PutObject", "s3:GetObject"], "Resource": "arn:aws:s3:::statements/*" },
      { "Effect": "Allow", "Action": "s3:ListBucket", "Resource": "arn:aws:s3:::statements" }
    ]
  }
  ```

- Choose keys that say nothing about a person. The key of the file is readable in the link, and
  links end up in mail programs, histories and logs. `2026/12/customer-1842.pdf` is fine, a name or
  an account number is not. The same goes for the name in `download_as`.

## A web application with axum

It has two routes:

- `POST /statements/1842` takes a PDF from another program of yours and answers with a link for
  the mail.
- `GET /statements/1842` is for a customer who has signed in to your application. It sends them
  to a link that lives for five minutes.

```sh
cargo add noglobe-client
cargo add tokio --features macros,rt-multi-thread
cargo add axum
```

```rust
use std::{env, time::Duration};

use axum::{
    Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::post,
};
use noglobe::{Client, LinkOptions, UploadOptions};

const BUCKET: &str = "statements";
const MINUTE: Duration = Duration::from_secs(60);
const DAY: Duration = Duration::from_secs(86_400);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let storage = Client::new(
        "https://files.example.com",
        env::var("NOGLOBE_ACCESS_KEY")?,
        env::var("NOGLOBE_SECRET_KEY")?,
    )?;
    let app = Router::new()
        .route("/statements/{customer}", post(receive).get(open))
        .layer(DefaultBodyLimit::max(20 << 20)) // axum takes 2 MiB if nothing is said
        .with_state(storage);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}

fn key(customer: u32) -> String {
    format!("2026/12/customer-{customer}.pdf")
}

fn saved_as() -> LinkOptions {
    LinkOptions::default().download_as("Statement December 2026.pdf")
}

/// Stores a PDF and answers with a link for the mail.
async fn receive(
    State(storage): State<Client>,
    Path(customer): Path<u32>,
    pdf: Bytes,
) -> Result<(StatusCode, String), Failure> {
    if !pdf.starts_with(b"%PDF-") {
        return Ok((StatusCode::BAD_REQUEST, "This is not a PDF.".into()));
    }
    let key = key(customer);
    let options = UploadOptions::default()
        .content_type("application/pdf")
        .expires_in(90 * DAY);
    storage.upload(BUCKET, &key, pdf, options).await?;
    let link = storage.create_link(BUCKET, &key, 30 * DAY, saved_as())?;
    Ok((StatusCode::CREATED, link))
}

/// Sends a customer to their statement.
async fn open(
    State(storage): State<Client>,
    Path(customer): Path<u32>,
) -> Result<Response, Failure> {
    // Check here that the person who asks is this customer.
    let key = key(customer);
    if !storage.exists(BUCKET, &key).await? {
        return Ok((StatusCode::NOT_FOUND, "There is no statement.").into_response());
    }
    let link = storage.create_link(BUCKET, &key, 5 * MINUTE, saved_as())?;
    Ok(Redirect::temporary(&link).into_response())
}

/// The details go into the log, not to the customer.
struct Failure(noglobe::Error);

impl From<noglobe::Error> for Failure {
    fn from(error: noglobe::Error) -> Self {
        Self(error)
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        eprintln!("storage: {:?}", self.0);
        (StatusCode::BAD_GATEWAY, "This does not work at the moment.").into_response()
    }
}
```

Try it with a PDF called `statement.pdf`:

```sh
curl --data-binary @statement.pdf http://127.0.0.1:3000/statements/1842
curl -L -o copy.pdf http://127.0.0.1:3000/statements/1842
```

The first command prints the link, the second follows the redirect and saves the PDF.

> The program does not check who calls it. In your application, protect the first route from the
> outside, and let the second one open only the statement of the person who has signed in.

One `Client` serves all requests: axum clones it for each, and the clones share their
connections.

## A job that mails all statements

The PDFs lie in a folder `outbox`, one for each customer: `outbox/1842.pdf`. The program stores
each, makes the link and mails it. If it stops in the middle, start it again.

```rust
use std::{env, io, path::Path, process::ExitCode, time::Duration};

use noglobe::{Client, Error, LinkOptions, UploadOptions};

const BUCKET: &str = "statements";
const MONTH: &str = "2026/12";
const DAY: Duration = Duration::from_secs(86_400);

struct Customer {
    number: u32,
    email: &'static str,
}

#[tokio::main]
async fn main() -> ExitCode {
    let variable = |name| env::var(name).unwrap_or_default();
    let (access_key, secret_key) = (variable("NOGLOBE_ACCESS_KEY"), variable("NOGLOBE_SECRET_KEY"));
    let storage = match Client::new("https://files.example.com", access_key, secret_key) {
        Ok(storage) => storage,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    // From your database.
    let customers = [
        Customer { number: 1842, email: "one@example.com" },
        Customer { number: 1843, email: "two@example.com" },
    ];
    let mut failed = 0;
    for customer in &customers {
        // One customer whose file is missing does not stop the others.
        if let Err(error) = send_statement(&storage, customer).await {
            eprintln!("customer {}: {error}", customer.number);
            failed += 1;
        }
    }
    if failed == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

async fn send_statement(storage: &Client, customer: &Customer) -> Result<(), Error> {
    let number = customer.number;
    let mark = format!("mailed/{MONTH}/customer-{number}");
    if storage.exists(BUCKET, &mark).await? {
        println!("customer {number}: mailed before");
        return Ok(());
    }

    let key = format!("{MONTH}/customer-{number}.pdf");
    let file = Path::new("outbox").join(format!("{number}.pdf"));
    let options = UploadOptions::default().expires_in(90 * DAY);
    storage.upload_file(BUCKET, &key, file, options).await?;

    let options = LinkOptions::default().download_as("Statement December 2026.pdf");
    let link = storage.create_link(BUCKET, &key, 30 * DAY, options)?;
    send_mail(customer.email, &format!("Your statement, until 30 days from now: {link}"))?;

    let options = UploadOptions::default().expires_in(90 * DAY);
    storage.upload(BUCKET, &mark, "", options).await?;
    println!("customer {number}: mailed");
    Ok(())
}

/// Put your mail library here.
fn send_mail(to: &str, text: &str) -> io::Result<()> {
    println!("to {to}: {text}");
    Ok(())
}
```

Run a second time, it prints `mailed before` for each customer.

### Why it is safe to run twice

- **The key follows from the month and the customer.** A second upload replaces the same file with
  the same content instead of making a second one.
- **A mark is stored after the mail**: an empty file under `mailed/`. The next run skips who has
  one. If you have a database, keep the mark there.
- If the program dies exactly between the mail and the mark, this customer gets the mail twice.
  The other order would lose the mail instead.
- Broken connections and an overloaded server do not need code of yours: the library
  [tries again](Errors-and-retries.md#what-is-repeated), up to three times.

Two copies of the job at the same moment would both send. Let your scheduler start only one.

If the first version of a file must never be replaced, upload it with
[`overwrite(false)`](Files.md#not-overwriting).

## What the link protects, and what it does not

- The bucket stays private. The link opens this one file and nothing else; changing any part of it
  makes it invalid.
- **Whoever has the link can open the file**, as often as they like, also when the mail is
  forwarded. Send it only to the customer, and let it live as short as you can.
- The link does not say who opened it.
- For very sensitive files do not mail a link to the file. Mail a link to your application, let the
  customer sign in, and give them a link for a few minutes, like `GET /statements/{customer}` above.
- After its time, or when the file is gone, a browser shows a page saying that the link does not
  work any more.
- To end a link early see [Links](Links.md#ending-a-link-early).
