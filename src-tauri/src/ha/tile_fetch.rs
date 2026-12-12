//! Downloads map tiles from the fixed OSM tile server and keeps them on disk for 7 days
//! (the OSM tile policy asks for at least that). Only tiles the user is looking at are fetched.

use super::tiles;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

const MAX_TILE_BYTES: usize = 300 * 1024;
const KEEP: Duration = Duration::from_secs(7 * 24 * 3600);

pub struct TileFetcher {
    http: reqwest::Client,
    dir: PathBuf,
}

impl TileFetcher {
    pub fn new(dir: PathBuf) -> Result<Self, String> {
        // A named User-Agent is required by the OSM tile policy; no redirects keep the host fixed.
        let agent = format!(
            "hacd/{} (+https://github.com/JamDevLab/hacd)",
            env!("CARGO_PKG_VERSION")
        );
        let http = reqwest::Client::builder()
            .user_agent(agent)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self { http, dir })
    }

    /// PNG bytes of one tile: from the cache when fresh, else from the server.
    pub async fn tile(&self, t: (u8, u32, u32)) -> Result<Vec<u8>, String> {
        let file = self.dir.join(format!("{}_{}_{}.png", t.0, t.1, t.2));
        if let Some(bytes) = fresh(&file) {
            return Ok(bytes);
        }
        let mut resp = self
            .http
            .get(tiles::url(t))
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if resp.status().as_u16() != 200 {
            return Err(format!("tile server answered {}", resp.status()));
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
            bytes.extend_from_slice(&chunk);
            if bytes.len() > MAX_TILE_BYTES {
                return Err("tile too large".into());
            }
        }
        if !tiles::is_png(&bytes) {
            return Err("tile is not a PNG".into());
        }
        // A failed cache write only costs a refetch.
        let _ = std::fs::create_dir_all(&self.dir).and_then(|()| std::fs::write(&file, &bytes));
        Ok(bytes)
    }
}

fn fresh(file: &PathBuf) -> Option<Vec<u8>> {
    let age = SystemTime::now()
        .duration_since(std::fs::metadata(file).ok()?.modified().ok()?)
        .ok()?;
    let bytes = std::fs::read(file).ok()?;
    (age < KEEP && bytes.len() <= MAX_TILE_BYTES && tiles::is_png(&bytes)).then_some(bytes)
}
