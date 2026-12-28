//! Bounded HTTP transport shared across independent live providers.
use crate::SourceError;
use std::io::Read;
use std::time::Duration;

const USER_AGENT: &str = "WorldData/0.1 (+https://cyberfracture.com)";

pub fn default_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(12)))
        .user_agent(USER_AGENT)
        .build()
        .into()
}

pub fn parse_retry_after(response: &ureq::http::Response<ureq::Body>) -> Option<u64> {
    response
        .headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|&secs| secs > 0)
        .map(|secs| secs.min(3600))
}

pub fn get_text(
    agent: &ureq::Agent,
    url: &str,
    max_bytes: usize,
) -> Result<(String, Option<u64>), SourceError> {
    let response = agent
        .get(url)
        .header("User-Agent", USER_AGENT)
        .config()
        .http_status_as_error(false)
        .build()
        .call()
        .map_err(|err| SourceError::new(format!("HTTP request failed: {err}")))?;
    let status = response.status();
    let retry_after = parse_retry_after(&response);
    if status.is_client_error() || status.is_server_error() {
        return Err(
            SourceError::new(format!("Upstream HTTP status {}", status.as_u16()))
                .with_retry_after(retry_after),
        );
    }
    let mut limited = response
        .into_body()
        .into_reader()
        .take((max_bytes + 1) as u64);
    let mut buf = Vec::new();
    limited
        .read_to_end(&mut buf)
        .map_err(|_| SourceError::new("Failed reading upstream response body"))?;
    if buf.len() > max_bytes {
        return Err(SourceError::new("Upstream response exceeded size bound"));
    }
    let text = String::from_utf8(buf)
        .map_err(|_| SourceError::new("Upstream response was not valid UTF-8"))?;
    Ok((text, retry_after))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    #[test]
    fn http_429_preserves_retry_after_header() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req = String::new();
            BufReader::new(&stream).read_line(&mut req).unwrap();
            write!(
                stream,
                "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 45\r\nContent-Length: 4\r\nConnection: close\r\n\r\nwait"
            )
            .unwrap();
        });
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .proxy(None)
            .timeout_global(Some(Duration::from_secs(2)))
            .build()
            .into();
        let err = get_text(&agent, &url, 1024).unwrap_err();
        assert_eq!(err.retry_after, Some(45));
        assert!(err.message.contains("429"));
        server.join().unwrap();
    }
}
