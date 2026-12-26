//! Against an empty server:
//! `node clients/test-server.mjs -- cargo test --manifest-path clients/rust/Cargo.toml`
//! in the noglobe repository. Without its variables this test does nothing.

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

use noglobe::*;
use serde_json::json;

const DAY: Duration = Duration::from_secs(86_400);
const MINUTE: Duration = Duration::from_secs(60);

fn refused<T: std::fmt::Debug>(result: Result<T, Error>) -> (u16, String) {
    match result {
        Err(Error::Refused { status, code, .. }) => (status, code),
        other => panic!("not refused: {other:?}"),
    }
}

fn near(a: SystemTime, b: SystemTime) -> bool {
    a.max(b).duration_since(a.min(b)).unwrap() < MINUTE
}

fn policy(action: &str, resource: &str) -> String {
    let statement = json!({ "Effect": "Allow", "Action": action, "Resource": resource });
    json!({ "Version": "2012-10-17", "Statement": [statement] }).to_string()
}

struct Server {
    endpoint: String,
    access_key: String,
    secret_key: String,
}

impl Server {
    fn client(&self) -> Client {
        Client::new(&self.endpoint, &self.access_key, &self.secret_key).unwrap()
    }

    fn admin(&self) -> Admin {
        Admin::new(&self.endpoint, &self.access_key, &self.secret_key).unwrap()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn server() -> Result<(), Error> {
    let Ok(endpoint) = std::env::var("NOGLOBE_ENDPOINT") else {
        eprintln!("skipped: NOGLOBE_ENDPOINT is not set");
        return Ok(());
    };
    let variable = |name| std::env::var(name).unwrap();
    let server = Server {
        endpoint,
        access_key: variable("NOGLOBE_ACCESS_KEY"),
        secret_key: variable("NOGLOBE_SECRET_KEY"),
    };
    let request = CreateBucketRequest {
        name: "rust-test".into(),
        ..Default::default()
    };
    server.admin().create_bucket(&request).await?;

    files(&server.client()).await?;
    local_files(&server.client()).await?;
    links(&server).await?;
    lists(&server.client()).await?;
    people(&server).await?;
    buckets(&server).await
}

async fn files(client: &Client) -> Result<(), Error> {
    let options = UploadOptions::default;
    let odd = "a b/ü+?&%'()*!~#\\ə.txt";
    let stored = client
        .upload(
            "rust-test",
            odd,
            "hello",
            options().metadata("Owner", "a  b"),
        )
        .await?;
    assert!(!stored.etag.is_empty() && stored.expires_at.is_none());
    assert_eq!(
        client.download("rust-test", odd).await?.text().await?,
        "hello"
    );
    let info = client.get_info("rust-test", odd).await?;
    assert_eq!(
        (info.size, info.content_type.as_str()),
        (5, "text/plain; charset=utf-8")
    );
    assert_eq!(
        info.metadata,
        BTreeMap::from([("owner".into(), "a  b".into())])
    );
    assert_eq!(info.etag, stored.etag);
    assert!(near(info.last_modified, SystemTime::now()));

    let again = client
        .upload("rust-test", odd, "again", options().overwrite(false))
        .await;
    assert_eq!(refused(again), (412, "PreconditionFailed".into()));
    client.upload("rust-test", odd, "again", options()).await?;
    client
        .upload("rust-test", "new", "new", options().overwrite(false))
        .await?;

    client.upload("rust-test", "empty", "", options()).await?;
    assert_eq!(client.get_info("rust-test", "empty").await?.size, 0);
    assert!(
        client
            .download("rust-test", "empty")
            .await?
            .bytes()
            .await?
            .is_empty()
    );

    let large = vec![7; 3 << 20];
    client
        .upload("rust-test", "large", large.clone(), options())
        .await?;
    let stream = || Body::wrap_stream(client_stream(large.clone()));
    let size = large.len() as u64;
    client
        .upload("rust-test", "stream", stream(), options().size(size))
        .await?;
    for key in ["large", "stream"] {
        assert!(client.download("rust-test", key).await?.bytes().await? == large);
    }
    for options in [
        options(),
        options().size(size + 1),
        options().size(size - 1),
    ] {
        let wrong = client.upload("rust-test", "x", stream(), options).await;
        assert!(matches!(wrong, Err(Error::Argument(_))), "{wrong:?}");
    }
    assert!(!client.exists("rust-test", "x").await?);
    assert!(client.exists("rust-test", odd).await?);

    match client.download("rust-test", "none").await {
        Err(Error::Refused {
            status: 404,
            code,
            request_id,
            ..
        }) => {
            assert!(code == "NoSuchKey" && !request_id.is_empty());
        }
        other => panic!("{other:?}"),
    }
    let missing = client.get_info("no-such-bucket-1", "x").await;
    assert_eq!(refused(missing), (404, "NotFound".into()));

    client.delete("rust-test", odd).await?;
    client.delete("rust-test", odd).await?;
    assert!(!client.exists("rust-test", odd).await?);
    Ok(())
}

/// Gives the data in pieces and does not say how much there is.
fn client_stream(data: Vec<u8>) -> tokio_util::io::ReaderStream<std::io::Cursor<Vec<u8>>> {
    tokio_util::io::ReaderStream::with_capacity(std::io::Cursor::new(data), 100_000)
}

async fn local_files(client: &Client) -> Result<(), Error> {
    let folder = std::env::temp_dir().join(format!("noglobe-rust-{}", std::process::id()));
    std::fs::create_dir_all(&folder)?;
    let content: Vec<u8> = (0..3_000_000_u32).map(|n| n as u8).collect();
    let (input, output) = (folder.join("in.pdf"), folder.join("out.pdf"));
    std::fs::write(&input, &content)?;
    std::fs::write(&output, "older")?;

    client
        .upload_file("rust-test", "in.pdf", &input, UploadOptions::default())
        .await?;
    assert_eq!(
        client.get_info("rust-test", "in.pdf").await?.content_type,
        "application/pdf"
    );
    client.download_file("rust-test", "in.pdf", &output).await?;
    assert!(std::fs::read(&output)? == content);
    let none = client
        .download_file("rust-test", "none", folder.join("none"))
        .await;
    assert_eq!(refused(none).0, 404);
    let options = UploadOptions::default();
    let none = client
        .upload_file("rust-test", "none", folder.join("none"), options)
        .await;
    assert!(matches!(none, Err(Error::Io(_))));

    let mut left: Vec<_> = std::fs::read_dir(&folder)?
        .map(|entry| entry.unwrap().file_name())
        .collect();
    left.sort();
    assert_eq!(left, ["in.pdf", "out.pdf"]);
    std::fs::remove_dir_all(&folder)?;
    Ok(())
}

async fn links(server: &Server) -> Result<(), Error> {
    let client = server.client();
    let http = reqwest::Client::new();
    let odd = "statements/ü 1+?.pdf";
    let options = UploadOptions::default().expires_in(90 * DAY);
    let stored = client.upload("rust-test", odd, "%PDF-1.7", options).await?;
    let expires_at = stored.expires_at.expect("the file ends");
    assert!(near(expires_at, SystemTime::now() + 90 * DAY));
    assert_eq!(
        client.get_info("rust-test", odd).await?.expires_at,
        Some(expires_at)
    );

    let options = LinkOptions::default().download_as("Çıxarış.pdf");
    let mail = http
        .get(client.create_link("rust-test", odd, 60 * DAY, options)?)
        .send()
        .await?;
    assert_eq!(mail.status(), 200);
    assert_eq!(mail.headers()["content-type"], "application/pdf");
    let disposition = mail.headers()["content-disposition"].to_str().unwrap();
    let start = "attachment; filename=\"__xar__.pdf\"; filename*=UTF-8''%C3%87";
    assert!(disposition.starts_with(start), "{disposition}");
    assert_eq!(mail.text().await?, "%PDF-1.7");
    let plain = client.create_link("rust-test", odd, MINUTE, LinkOptions::default())?;
    assert_eq!(http.get(plain).send().await?.status(), 200);

    let address = client.create_upload_link("rust-test", "from-browser.txt", MINUTE)?;
    assert_eq!(http.put(address).body("sent").send().await?.status(), 200);
    assert_eq!(
        client
            .download("rust-test", "from-browser.txt")
            .await?
            .text()
            .await?,
        "sent"
    );

    let wrong = Client::new(&server.endpoint, &server.access_key, "wrong")?;
    let info = wrong.get_info("rust-test", odd).await;
    assert_eq!(refused(info), (403, "AccessDenied".into()));
    assert_eq!(refused(wrong.exists("rust-test", odd).await).0, 403);
    let download = wrong.download("rust-test", odd).await;
    assert_eq!(refused(download), (403, "SignatureDoesNotMatch".into()));
    let link = wrong.create_link("rust-test", odd, MINUTE, LinkOptions::default())?;
    assert_eq!(http.get(link).send().await?.status(), 403);
    Ok(())
}

async fn lists(client: &Client) -> Result<(), Error> {
    // More than one page, from many tasks.
    let mut tasks = Vec::new();
    for task in 0..13 {
        let client = client.clone();
        tasks.push(tokio::spawn(async move {
            for n in (task..1001).step_by(13) {
                let key = format!("many/ü+ <&> {n}");
                client
                    .upload("rust-test", &key, "", UploadOptions::default())
                    .await?;
            }
            Ok::<_, Error>(())
        }));
    }
    for task in tasks {
        task.await.unwrap()?;
    }
    let mut keys = std::collections::BTreeSet::new();
    let mut files = client.list("rust-test", "many/");
    while let Some(file) = files.next().await? {
        assert!(file.size == 0 && near(file.last_modified, SystemTime::now()));
        assert!(keys.insert(file.key));
    }
    assert!(files.next().await?.is_none());
    assert_eq!(keys.len(), 1001);
    assert!(keys.contains("many/ü+ <&> 1000"));

    let mut one = client.list("rust-test", "in.pdf");
    let file = one.next().await?.expect("a file");
    assert_eq!(
        file.etag,
        client.get_info("rust-test", "in.pdf").await?.etag
    );
    assert!(client.list("rust-test", "nothing/").next().await?.is_none());
    assert_eq!(
        refused(client.list("no-such-bucket-1", "").next().await).0,
        404
    );
    Ok(())
}

async fn people(server: &Server) -> Result<(), Error> {
    let admin = server.admin();
    let document = policy("s3:GetObject", "arn:aws:s3:::rust-test/*");
    admin
        .set_policy(&SetPolicyRequest {
            name: "read-rust".into(),
            document,
        })
        .await?;
    let robot = CreateUserRequest {
        name: "robot".into(),
        policies: Some(vec!["read-rust".into()]),
        ..Default::default()
    };
    admin.create_user(&robot).await?;
    admin
        .create_group(&CreateGroupRequest {
            name: "team".into(),
        })
        .await?;
    admin
        .add_group_member(
            "team",
            &AddGroupMemberRequest {
                user: "robot".into(),
            },
        )
        .await?;
    assert_eq!(admin.get_group("team").await?.members, ["robot"]);
    let question = SimulatePolicyRequest {
        user: "robot".into(),
        action: "s3:GetObject".into(),
        resource: "arn:aws:s3:::rust-test/x".into(),
        ..Default::default()
    };
    assert!(admin.simulate_policy(&question).await?.allowed);

    let options = CreateAccessKeyRequest {
        description: Some("rust".into()),
        ..Default::default()
    };
    let key = admin.create_access_key("robot", &options).await?;
    let robot = Server {
        endpoint: server.endpoint.clone(),
        access_key: key.access_key_id.clone(),
        secret_key: key.secret_key.clone(),
    };
    let client = robot.client();
    assert_eq!(
        client
            .download("rust-test", "from-browser.txt")
            .await?
            .text()
            .await?,
        "sent"
    );
    let denied = (403, "AccessDenied".to_string());
    let upload = client
        .upload("rust-test", "x", "x", UploadOptions::default())
        .await;
    assert_eq!(refused(upload), denied);
    assert_eq!(refused(robot.admin().list_users().await), denied);

    let inactive = SetAccessKeyStatusRequest {
        status: "inactive".into(),
    };
    admin
        .set_access_key_status(&key.access_key_id, &inactive)
        .await?;
    assert_eq!(
        refused(client.download("rust-test", "from-browser.txt").await).0,
        403
    );
    admin.delete_access_key(&key.access_key_id).await?;
    admin.reset_user_mfa("robot").await?;
    admin.remove_group_member("team", "robot").await?;
    admin.delete_group("team").await?;
    admin.delete_user("robot").await?;
    admin.delete_policy("read-rust").await
}

async fn buckets(server: &Server) -> Result<(), Error> {
    let (admin, client) = (server.admin(), server.client());
    let rule = LifecycleRule {
        id: "r".into(),
        expire_days: Some(1),
        ..Default::default()
    };
    let rules = SetBucketLifecycleRequest { rules: vec![rule] };
    admin.set_bucket_lifecycle("rust-test", &rules).await?;
    assert_eq!(
        admin.get_bucket_lifecycle("rust-test").await?.rules[0].expire_days,
        Some(1)
    );

    let tags = BTreeMap::from([("team".into(), "media".into())]);
    admin
        .set_bucket_tags("rust-test", &SetBucketTagsRequest { tags })
        .await?;
    assert_eq!(
        admin.get_bucket("rust-test").await?["tags"],
        json!({ "team": "media" })
    );
    let tags = BTreeMap::from([("a".into(), "b".into())]);
    let request = SetObjectTagsRequest {
        key: "in.pdf".into(),
        tags,
    };
    admin.set_object_tags("rust-test", &request).await?;
    let request = ListObjectVersionsRequest {
        key: "in.pdf".into(),
    };
    assert_eq!(
        admin
            .list_object_versions("rust-test", &request)
            .await?
            .versions
            .len(),
        1
    );

    assert_eq!(admin.get_cluster().await?.scrub.days, 30);
    let answer = admin.request(Method::GET, "/buckets", &[], None).await?;
    assert_eq!(answer["buckets"].as_array().unwrap().len(), 1);
    let query = [("key", "in.pdf")];
    let answer = admin
        .request(Method::GET, "/buckets/rust-test/versions", &query, None)
        .await?;
    assert_eq!(answer["versions"].as_array().unwrap().len(), 1);

    assert_eq!(refused(admin.delete_bucket("rust-test").await).0, 409);
    let folder = DeleteObjectsRequest {
        prefix: Some("many/".into()),
        ..Default::default()
    };
    while admin.delete_objects("rust-test", &folder).await?.more {}
    let mut rest = client.list("rust-test", "");
    while let Some(file) = rest.next().await? {
        client.delete("rust-test", &file.key).await?;
    }
    admin.delete_bucket("rust-test").await?;

    // Object lock, first without a default retention, then with one, then without.
    let lock = CreateBucketRequest {
        name: "rust-lock".into(),
        versioning: Some(true),
        ..Default::default()
    };
    admin.create_bucket(&lock).await?;
    let day = SetBucketObjectLockDefault {
        mode: "GOVERNANCE".into(),
        period: 1,
        years: false,
    };
    for default in [None, Some(day), None] {
        let expected = json!(default);
        let request = SetBucketObjectLockRequest { default };
        admin.set_bucket_object_lock("rust-lock", &request).await?;
        let bucket = admin.get_bucket("rust-lock").await?;
        assert_eq!(
            bucket["object_lock"],
            json!({ "default": expected }),
            "{bucket}"
        );
    }
    admin.delete_bucket("rust-lock").await?;
    assert_eq!(refused(admin.get_bucket("rust-test").await).0, 404);
    Ok(())
}
