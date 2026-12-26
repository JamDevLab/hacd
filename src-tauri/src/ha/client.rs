//! Thin HTTP client. Payloads and response rules live in `registration` and `webhook`.

use super::HaError;
use super::public_dns::PublicOnly;
use super::registration::{RegistrationRequest, RegistrationResponse, valid_webhook_id};
use super::webhook::parse_webhook_response;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;
use url::Url;

/// reqwest errors include the URL, which can contain the webhook id (a credential).
fn net_err(e: reqwest::Error) -> HaError {
    HaError::Network(e.without_url().to_string())
}

#[derive(Debug)]
pub struct Image {
    pub mime: String,
    pub bytes: Vec<u8>,
}

impl Image {
    /// For the toast window, which has no network access of its own.
    pub fn data_url(&self) -> String {
        use base64::Engine;
        let b64 = base64::engine::general_purpose::STANDARD.encode(&self.bytes);
        format!("data:{};base64,{b64}", self.mime)
    }

    /// File extension for saving it for OS notifications (they need a local file).
    pub fn extension(&self) -> &'static str {
        match self.mime.split(';').next().unwrap_or_default().trim() {
            "image/png" => "png",
            "image/jpeg" => "jpg",
            "image/gif" => "gif",
            "image/webp" => "webp",
            "image/bmp" => "bmp",
            "audio/mpeg" | "audio/mp3" => "mp3",
            "audio/ogg" | "application/ogg" => "ogg",
            "audio/flac" | "audio/x-flac" => "flac",
            m if m.starts_with("audio/") => "wav",
            _ => "img",
        }
    }
}

/// Only these are shown; anything else (SVG, HTML, ...) is ignored.
fn image_mime(content_type: &str) -> Option<&'static str> {
    let essence = content_type.split(';').next()?.trim().to_ascii_lowercase();
    [
        "image/png",
        "image/jpeg",
        "image/gif",
        "image/webp",
        "image/bmp",
    ]
    .into_iter()
    .find(|m| *m == essence)
}

fn audio_mime(content_type: &str) -> Option<&'static str> {
    let essence = content_type.split(';').next()?.trim().to_ascii_lowercase();
    [
        "audio/wav",
        "audio/x-wav",
        "audio/wave",
        "audio/vnd.wave",
        "audio/mpeg",
        "audio/mp3",
        "audio/ogg",
        "application/ogg",
        "audio/flac",
        "audio/x-flac",
    ]
    .into_iter()
    .find(|m| *m == essence)
}

const MAX_IMAGE_BYTES: u64 = 5 * 1024 * 1024;
const MAX_AUDIO_BYTES: u64 = 30 * 1024 * 1024;

/// A path (`/api/camera_proxy/...`) is resolved against HA. Returns the URL and whether it is HA itself.
pub fn resolve_image(base: &Url, image: &str) -> Result<(Url, bool), HaError> {
    let url = base
        .join(image)
        .map_err(|e| HaError::InvalidUrl(e.to_string()))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(HaError::InvalidUrl("image must be http(s)".into()));
    }
    // `origin()` ignores `user:pass@`, so a crafted URL could pass for HA and get the token.
    if !url.username().is_empty() || url.password().is_some() {
        return Err(HaError::InvalidUrl(
            "image URL must not contain credentials".into(),
        ));
    }
    let same_origin = url.origin() == base.origin();
    Ok((url, same_origin))
}

/// Loopback, private and link-local targets. Other names are checked when they are looked up (`PublicOnly`).
fn is_internal_host(url: &Url) -> bool {
    match url.host() {
        // `Url` has already lowercased the name.
        Some(url::Host::Domain(d)) => {
            let d = d.trim_end_matches('.');
            d == "localhost" || d.ends_with(".localhost")
        }
        Some(url::Host::Ipv4(ip)) => is_internal_ip(ip.into()),
        Some(url::Host::Ipv6(ip)) => is_internal_ip(ip.into()),
        None => true,
    }
}

/// Also covers 100.64.0.0/10, the devices of a Tailscale network. `is_local_ip` leaves them out:
/// Home Assistant behind a VPN address does not mean that this PC is at home.
pub(super) fn is_internal_ip(ip: IpAddr) -> bool {
    let shared = matches!(ip.to_canonical(), IpAddr::V4(v4)
        if v4.octets()[0] == 100 && (v4.octets()[1] & 0xc0) == 64);
    shared || is_local_ip(ip)
}

pub(crate) fn is_local_ip(ip: IpAddr) -> bool {
    // `::ffff:192.168.1.1` reaches the IPv4 address.
    match ip.to_canonical() {
        IpAddr::V4(ip) => {
            ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_unspecified()
        }
        IpAddr::V6(ip) => {
            ip.is_loopback()
                || ip.is_unspecified()
                || (ip.segments()[0] & 0xfe00) == 0xfc00
                || (ip.segments()[0] & 0xffc0) == 0xfe80
        }
    }
}

const TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Clone)]
pub struct HaClient {
    base: Url,
    http: reqwest::Client,
    /// For other servers.
    external: reqwest::Client,
}

/// Counts what arrives: Content-Length is missing in a chunked answer.
async fn read_limited(mut resp: reqwest::Response, max: usize) -> Result<Vec<u8>, HaError> {
    let mut bytes = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(net_err)? {
        if bytes.len() + chunk.len() > max {
            return Err(HaError::InvalidResponse("answer too large".into()));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

pub(super) async fn read_json<T: DeserializeOwned>(
    resp: reqwest::Response,
    max: usize,
) -> Result<T, HaError> {
    let bytes = read_limited(resp, max).await?;
    serde_json::from_slice(&bytes).map_err(|e| HaError::InvalidResponse(e.to_string()))
}

/// Accepts only http/https base URLs, e.g. `http://127.0.0.1:8123`. Credentials are refused:
/// the token is the only credential, and it must not end up in the settings file. The path
/// always ends in `/`, so `join` keeps a sub-path such as `/ha`.
pub fn parse_base_url(input: &str) -> Result<Url, HaError> {
    let mut url = Url::parse(input.trim()).map_err(|e| HaError::InvalidUrl(e.to_string()))?;
    if !matches!(url.scheme(), "http" | "https") || url.host().is_none() {
        return Err(HaError::InvalidUrl("must be http(s)://host[:port]".into()));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(HaError::InvalidUrl(
            "must not contain a user name or password".into(),
        ));
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(HaError::InvalidUrl("must not contain ? or #".into()));
    }
    if !url.path().ends_with('/') {
        let path = format!("{}/", url.path());
        url.set_path(&path);
    }
    Ok(url)
}

impl HaClient {
    pub fn new(base_url: &str) -> Result<Self, HaError> {
        let builder = || {
            reqwest::Client::builder()
                .timeout(TIMEOUT)
                // The webhook id is the credential; never send it to a redirect target.
                .redirect(reqwest::redirect::Policy::none())
        };
        Ok(Self {
            base: parse_base_url(base_url)?,
            http: builder().build().map_err(net_err)?,
            external: builder()
                .dns_resolver(Arc::new(PublicOnly))
                .build()
                .map_err(net_err)?,
        })
    }

    fn endpoint(&self, path: &str) -> Result<Url, HaError> {
        self.base
            .join(path)
            .map_err(|e| HaError::InvalidUrl(e.to_string()))
    }

    /// Every request with a token or the webhook id goes through here.
    async fn send(&self, request: reqwest::RequestBuilder) -> Result<reqwest::Response, HaError> {
        super::guard::check(&self.base).await?;
        request.send().await.map_err(net_err)
    }

    pub async fn register(
        &self,
        token: &str,
        req: &RegistrationRequest,
    ) -> Result<RegistrationResponse, HaError> {
        let request = self
            .http
            .post(self.endpoint("api/mobile_app/registrations")?)
            .bearer_auth(token)
            .json(req);
        let resp = self.send(request).await?;
        match resp.status().as_u16() {
            200 | 201 => read_json(resp, 64 * 1024).await,
            401 | 403 => Err(HaError::Unauthorized),
            status => Err(HaError::UnexpectedStatus { status }),
        }
    }

    pub fn base_url(&self) -> &Url {
        &self.base
    }

    /// Loads a notification image. The token is only sent to the HA server itself, and other
    /// hosts are contacted only if `allow_external` is set.
    pub async fn fetch_image(
        &self,
        token: &str,
        image: &str,
        allow_external: bool,
    ) -> Result<Image, HaError> {
        self.fetch_limited(token, image, allow_external, image_mime, MAX_IMAGE_BYTES)
            .await
    }

    /// Loads an audio file (wav, mp3, ogg, flac) for `command_play_sound`. Only HA itself is contacted.
    pub async fn fetch_audio(&self, token: &str, url: &str) -> Result<Image, HaError> {
        self.fetch_limited(token, url, false, audio_mime, MAX_AUDIO_BYTES)
            .await
    }

    async fn fetch_limited(
        &self,
        token: &str,
        image: &str,
        allow_external: bool,
        accept: fn(&str) -> Option<&'static str>,
        max: u64,
    ) -> Result<Image, HaError> {
        let (url, same_origin) = resolve_image(&self.base, image)?;
        if !same_origin && !allow_external {
            return Err(HaError::InvalidUrl(
                "external image URLs are disabled".into(),
            ));
        }
        if !same_origin && is_internal_host(&url) {
            return Err(HaError::InvalidUrl(
                "external image URLs must not point to this machine or LAN".into(),
            ));
        }
        let req = if same_origin {
            self.http.get(url).bearer_auth(token)
        } else {
            self.external.get(url)
        };
        let mut resp = self.send(req).await?;
        let status = resp.status().as_u16();
        if status != 200 {
            return Err(HaError::UnexpectedStatus { status });
        }
        let mime = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .and_then(accept)
            .ok_or_else(|| HaError::InvalidResponse("not a supported file type".into()))?;
        let too_large = || HaError::InvalidResponse("file too large".into());
        if resp.content_length().unwrap_or(0) > max {
            return Err(too_large());
        }
        // Content-Length can be missing or wrong, so count what actually arrives.
        let mut bytes = Vec::new();
        while let Some(chunk) = resp.chunk().await.map_err(net_err)? {
            if (bytes.len() + chunk.len()) as u64 > max {
                return Err(too_large());
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok(Image {
            mime: mime.into(),
            bytes,
        })
    }

    /// GETs a public JSON document without any credential, capped at 64 KiB.
    pub(super) async fn public_json(
        &self,
        path: &str,
        timeout: Duration,
    ) -> Result<Value, HaError> {
        let get = self.http.get(self.endpoint(path)?).timeout(timeout);
        read_json(get.send().await.map_err(net_err)?, 64 * 1024).await
    }

    /// GETs a JSON document from HA itself (`path` is relative to the base URL), capped at 2 MiB.
    pub async fn get_json(&self, token: &str, path: &str) -> Result<Value, HaError> {
        let request = self.http.get(self.endpoint(path)?).bearer_auth(token);
        let resp = self.send(request).await?;
        let status = resp.status().as_u16();
        if status != 200 {
            return Err(HaError::UnexpectedStatus { status });
        }
        read_json(resp, 2 * 1024 * 1024).await
    }

    /// POSTs JSON to HA itself and returns the JSON answer.
    pub async fn post_json(&self, token: &str, path: &str, body: &Value) -> Result<Value, HaError> {
        let request = self
            .http
            .post(self.endpoint(path)?)
            .bearer_auth(token)
            .json(body);
        let resp = self.send(request).await?;
        let status = resp.status().as_u16();
        if status != 200 {
            return Err(HaError::UnexpectedStatus { status });
        }
        read_json(resp, 64 * 1024).await
    }

    pub async fn webhook(&self, webhook_id: &str, body: &Value) -> Result<Value, HaError> {
        self.webhook_within(webhook_id, body, TIMEOUT).await
    }

    /// For requests that HA answers slowly.
    pub async fn webhook_within(
        &self,
        webhook_id: &str,
        body: &Value,
        timeout: Duration,
    ) -> Result<Value, HaError> {
        if !valid_webhook_id(webhook_id) {
            return Err(HaError::InvalidResponse("malformed webhook id".into()));
        }
        let request = self
            .http
            .post(self.endpoint(&format!("api/webhook/{webhook_id}"))?)
            .timeout(timeout)
            .json(body);
        let resp = self.send(request).await?;
        let status = resp.status().as_u16();
        let bytes = read_limited(resp, 2 * 1024 * 1024).await?;
        parse_webhook_response(status, &String::from_utf8_lossy(&bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_http_and_https_only() {
        assert!(parse_base_url("http://127.0.0.1:8123").is_ok());
        assert!(parse_base_url(" https://ha.example.org/ ").is_ok());
        assert!(parse_base_url("file:///etc/passwd").is_err());
        assert!(parse_base_url("ha.local:8123").is_err());
    }

    #[test]
    fn refuses_credentials_in_the_base_url() {
        assert!(parse_base_url("https://user:pass@ha.example.org").is_err());
        assert!(parse_base_url("https://user@ha.example.org").is_err());
    }

    #[test]
    fn image_paths_resolve_against_ha_and_only_ha_gets_the_token() {
        let base = parse_base_url("http://127.0.0.1:8123").unwrap();
        let (u, own) = resolve_image(&base, "/api/camera_proxy/camera.door").unwrap();
        assert_eq!(
            u.as_str(),
            "http://127.0.0.1:8123/api/camera_proxy/camera.door"
        );
        assert!(own);
        let (_, own) = resolve_image(&base, "https://example.org/cat.png").unwrap();
        assert!(!own);
        let (_, own) = resolve_image(&base, "http://127.0.0.1:9999/x.png").unwrap();
        assert!(!own, "other port is another origin");
        assert!(resolve_image(&base, "file:///etc/passwd").is_err());
    }

    #[test]
    fn only_raster_image_types_are_accepted() {
        assert_eq!(image_mime("image/PNG; charset=binary"), Some("image/png"));
        assert_eq!(image_mime("image/jpeg"), Some("image/jpeg"));
        assert_eq!(image_mime("image/svg+xml"), None);
        assert_eq!(image_mime("text/html"), None);
        assert_eq!(image_mime(""), None);
    }

    #[tokio::test]
    async fn external_image_urls_are_refused_unless_allowed() {
        let c = HaClient::new("http://127.0.0.1:1").unwrap();
        let err = c
            .fetch_image("t", "https://example.org/cat.png", false)
            .await
            .unwrap_err();
        assert!(matches!(err, HaError::InvalidUrl(_)), "{err}");
    }

    #[test]
    fn image_urls_with_credentials_are_refused() {
        let base = Url::parse("http://ha.local:8123/").unwrap();
        assert!(resolve_image(&base, "http://ha.local:8123@evil.example/x.png").is_err());
        assert!(resolve_image(&base, "http://u:p@ha.local:8123/x.png").is_err());
        assert!(resolve_image(&base, "/api/camera_proxy/x").is_ok());
    }

    #[test]
    fn base_url_rejects_query_and_keeps_subpath() {
        assert!(parse_base_url("http://h:8123/?a=1").is_err());
        assert!(parse_base_url("http://h:8123/#x").is_err());
        let c = HaClient::new("http://h:8123/ha").unwrap();
        assert_eq!(
            c.endpoint("api/webhook/abc").unwrap().as_str(),
            "http://h:8123/ha/api/webhook/abc"
        );
    }

    #[tokio::test]
    async fn malformed_webhook_ids_are_not_sent() {
        let c = HaClient::new("http://127.0.0.1:1").unwrap();
        let err = c.webhook("../x", &serde_json::json!({})).await.unwrap_err();
        assert!(matches!(err, HaError::InvalidResponse(_)), "{err}");
    }

    #[test]
    fn internal_hosts_are_detected() {
        for u in [
            "http://127.0.0.1/a.png",
            "http://10.0.0.5/a.png",
            "http://169.254.169.254/a.png",
            "http://192.168.1.1/a.png",
            "http://[::1]/a.png",
            "http://[fd00::1]/a.png",
            "http://localhost/a.png",
            "http://localhost./a.png",
            "http://printer.localhost/a.png",
            "http://[::ffff:192.168.1.1]/a.png",
            "http://[::ffff:127.0.0.1]/a.png",
            "http://100.64.0.1/a.png",
            "http://100.127.255.254/a.png",
            "http://[::ffff:100.100.1.1]/a.png",
        ] {
            assert!(is_internal_host(&Url::parse(u).unwrap()), "{u}");
        }
        assert!(!is_internal_host(
            &Url::parse("https://example.org/a.png").unwrap()
        ));
        assert!(!is_internal_host(
            &Url::parse("http://8.8.8.8/a.png").unwrap()
        ));
        for public in ["100.63.255.255", "100.128.0.1"] {
            assert!(!is_internal_ip(public.parse().unwrap()), "{public}");
        }
        assert!(!is_local_ip("100.100.1.1".parse().unwrap()));
        assert!(!is_internal_host(
            &Url::parse("http://[::ffff:8.8.8.8]/a.png").unwrap()
        ));
    }

    #[test]
    fn image_data_url_and_extension() {
        let img = Image {
            mime: "image/png".into(),
            bytes: vec![1, 2, 3],
        };
        assert_eq!(img.data_url(), "data:image/png;base64,AQID");
        assert_eq!(img.extension(), "png");
        let jpg = Image {
            mime: "image/jpeg; charset=binary".into(),
            bytes: vec![],
        };
        assert_eq!(jpg.extension(), "jpg");
    }

    #[tokio::test]
    async fn network_errors_do_not_contain_the_webhook_id() {
        // Port 1 on localhost is closed, so this fails fast with a connect error.
        let c = HaClient::new("http://127.0.0.1:1").unwrap();
        let err = c
            .webhook(
                "secretwebhookid0123456789abcdefghij",
                &serde_json::json!({}),
            )
            .await
            .unwrap_err();
        assert!(matches!(err, HaError::Network(_)));
        assert!(
            !err.to_string()
                .contains("secretwebhookid0123456789abcdefghij"),
            "{err}"
        );
    }

    #[test]
    fn endpoint_joins_without_double_slash() {
        let c = HaClient::new("http://127.0.0.1:8123/").unwrap();
        assert_eq!(
            c.endpoint("api/webhook/abc").unwrap().as_str(),
            "http://127.0.0.1:8123/api/webhook/abc"
        );
    }
}
