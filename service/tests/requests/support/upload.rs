use axum::http::{HeaderName, HeaderValue};
use loco_rs::TestServer;
use serde_json::Value;

/// Uploads each of `files` as a part named `field` of a multipart form;
/// returns the status and the JSON body.
pub async fn upload(
    request: &TestServer,
    path: &str,
    token: &str,
    field: &str,
    files: &[(&str, &[u8])],
    key: Option<&str>,
) -> (u16, Value) {
    let boundary = "zerpto-test-boundary";
    let mut body = Vec::new();
    for (filename, content) in files {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{field}\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(content);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());

    let mut req = request
        .post(path)
        .add_header(
            HeaderName::from_static("authorization"),
            HeaderValue::from_str(&format!("Bearer {token}")).unwrap(),
        )
        .content_type(&format!("multipart/form-data; boundary={boundary}"))
        .bytes(body.into());
    if let Some(key) = key {
        req = req.add_header(
            HeaderName::from_static("idempotency-key"),
            HeaderValue::from_str(key).unwrap(),
        );
    }
    let res = req.await;
    let status = res.status_code().as_u16();
    (
        status,
        serde_json::from_str(&res.text()).unwrap_or(Value::Null),
    )
}
