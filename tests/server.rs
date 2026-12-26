use std::time::{Duration, SystemTime, UNIX_EPOCH};

use noglobe_client::*;

#[test]
fn totp_follows_rfc_6238() {
    let at = UNIX_EPOCH + Duration::from_secs(59);
    assert_eq!(totp("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ", at).unwrap(), "287082");
    assert!(totp("not base32!", at).is_err());
}

/// Needs a fresh test instance: `NOGLOBE_TEST_ADDRESS` and
/// `NOGLOBE_TEST_PASSWORD` of its root user, who has no second factor yet.
#[tokio::test]
async fn server() -> Result<(), Error> {
    let Ok(address) = std::env::var("NOGLOBE_TEST_ADDRESS") else {
        eprintln!("skipped: NOGLOBE_TEST_ADDRESS is not set");
        return Ok(());
    };
    let password = std::env::var("NOGLOBE_TEST_PASSWORD").unwrap();
    let c = Client::new(&address)?;
    assert!(matches!(c.login("root", "wrong password", None).await, Err(Error::Refused { status: 401, .. })));
    assert_eq!(c.login("root", &password, None).await?.status, "mfa_enrollment_required");
    let e = c.start_mfa_enrollment(&Default::default()).await?;
    let code = totp(&e.secret, SystemTime::now())?;
    let done = c.finish_mfa_enrollment(&FinishMfaEnrollmentRequest { enrollment_token: e.enrollment_token, code }).await?;

    c.create_bucket(&CreateBucketRequest { name: "rust-test".into(), versioning: Some(true), ..Default::default() }).await?;
    let key = "a b/ü?.txt".to_string();
    let put = |overwrite| PutObjectRequest { key: key.clone(), overwrite: Some(overwrite) };
    c.put_object("rust-test", &put(false), "one").await?;
    let again = c.put_object("rust-test", &put(false), "two").await.unwrap_err();
    assert_eq!(again.code(), Some("ObjectExists"));
    c.put_object("rust-test", &put(true), "two").await?;
    let o = c.get_object("rust-test", &GetObjectRequest { key: key.clone(), ..Default::default() }).await?;
    assert_eq!(o.text().await?, "two");
    let v = c.list_object_versions("rust-test", &ListObjectVersionsRequest { key: key.clone() }).await?;
    assert_eq!((v.versions.len(), v.versions[1].size), (2, Some(3)));

    c.create_user(&CreateUserRequest { name: "robot".into(), ..Default::default() }).await?;
    let k = c.create_key("root", &CreateKeyRequest { description: Some("rust".into()), ..Default::default() }).await?;
    assert!(!c.s3_settings(&k, "us-east-1").secret_access_key.is_empty());
    c.delete_key(&k.access_key_id).await?;
    c.delete_user("robot").await?;
    let rule = LifecycleRule { id: "r".into(), enabled: true, expire_days: Some(3), ..Default::default() };
    c.put_bucket_lifecycle("rust-test", &PutBucketLifecycleRequest { rules: vec![rule] }).await?;
    assert_eq!(c.get_bucket_lifecycle("rust-test").await?.rules[0].expire_days, Some(3));
    c.logout().await?;
    assert!(c.list_buckets().await.is_err());
    let code = SecondFactor::RecoveryCode(done.recovery_codes[0].clone());
    c.login("root", &password, Some(&code)).await?;
    Ok(())
}
