/// The path and query of an absolute link the API handed out, to call it on
/// the test server.
pub fn local(url: &str) -> String {
    url[url.find("/v1/").expect("an API link")..].to_string()
}
