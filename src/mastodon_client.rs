//! Mastodon API interaction — auth, fetching, and posting.
//!
//! Thin wrappers over the `megalodon` client library. The source
//! account provides the corpus; the destination account publishes.

use anyhow::{Context, Result};
use megalodon::{generator, Megalodon, SNS};

/// The client type the rest of the bot passes around.
pub type Mastodon = Box<dyn Megalodon + Send + Sync>;

/// Build a `Mastodon` client from base URL and access token.
///
/// Fails if the underlying HTTP client cannot be built.
pub fn init_mastodon(base_url: &str, access_token: &str) -> Result<Mastodon> {
    generator(
        SNS::Mastodon,
        base_url.to_string(),
        Some(access_token.to_string()),
        None,
    )
    .context("could not build the Mastodon client")
}

/// Resolve a Mastodon account ID from a username.
///
/// Placeholder — the actual API lookup isn't wired yet.
pub fn get_account_id(_client: &Mastodon, _username: &str) -> Option<String> {
    None // Placeholder
}

/// Fetch all recent posts from an account, cleaning each one.
///
/// Placeholder — the paginated API call isn't wired yet.
/// `cleaner` is a function that strips/normalises each post's text.
pub fn fetch_account_posts<F>(_client: &Mastodon, _account_id: &str, _cleaner: F) -> Vec<String>
where
    F: Fn(&str) -> String,
{
    Vec::new() // Placeholder
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// Accept one request, answer it with a 404 and hand back what was sent.
    fn serve_once() -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut buf = [0; 1024];
            while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                let read = stream.read(&mut buf).unwrap();
                if read == 0 {
                    break;
                }
                request.extend_from_slice(&buf[..read]);
            }
            stream
                .write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n\r\n")
                .unwrap();
            String::from_utf8_lossy(&request).to_lowercase()
        });
        (base_url, server)
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn client_sends_the_token_to_the_base_url() {
        let (base_url, server) = serve_once();
        let client = init_mastodon(&base_url, "test-token").unwrap();
        let _ = client.verify_account_credentials().await;
        let request = server.join().unwrap();
        assert!(request.starts_with("get /api/v1/accounts/verify_credentials "));
        assert!(request.contains("authorization: bearer test-token"));
    }
}
