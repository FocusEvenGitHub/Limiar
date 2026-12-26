//! Imagens do Data Dragon, com cache em disco limitado. É o único acesso à rede da v0.1.
use limiar_client::collection::catalog;
use std::{
    error::Error,
    fs,
    path::Path,
    time::{Duration, SystemTime},
};
use tauri::{
    AppHandle, Manager,
    http::{Response, StatusCode, header},
};
use tokio::sync::Semaphore;

const CACHE_LIMIT: u64 = 150 * 1024 * 1024;
const FILE_LIMIT: usize = 4 * 1024 * 1024;
const CONCURRENCY: usize = 6;

pub struct Art {
    http: reqwest::Client,
    slots: Semaphore,
}

impl Art {
    pub fn new() -> reqwest::Result<Self> {
        let http = reqwest::Client::builder()
            .https_only(true)
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .build()?;
        Ok(Self { http, slots: Semaphore::new(CONCURRENCY) })
    }
}

/// Traduz `/tipo/id` para o arquivo local e a URL. Aceita só tipos e nomes conhecidos.
fn locate(path: &str) -> Option<(String, String)> {
    let (kind, id) = path.trim_start_matches('/').split_once('/')?;
    if id.is_empty() || id.len() > 48 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return None;
    }
    let (ext, base) = match kind {
        "splash" | "loading" | "tiles" => ("jpg", format!("img/champion/{kind}")),
        "spell" | "item" => ("png", format!("{}/img/{kind}", catalog().version)),
        _ => return None,
    };
    Some((format!("{kind}-{id}.{ext}"), format!("https://ddragon.leagueoflegends.com/cdn/{base}/{id}.{ext}")))
}

pub async fn respond(app: &AppHandle, path: &str) -> Response<Vec<u8>> {
    let reply = |status, mime: &str, body| {
        Response::builder()
            .status(status)
            .header(header::CONTENT_TYPE, mime)
            .header(header::CACHE_CONTROL, "max-age=86400")
            .body(body)
            .expect("cabeçalhos constantes")
    };
    let Some((file, url)) = locate(path) else {
        return reply(StatusCode::BAD_REQUEST, "text/plain", vec![]);
    };
    match load(app, &file, &url).await {
        Ok(body) => {
            reply(StatusCode::OK, if file.ends_with("png") { "image/png" } else { "image/jpeg" }, body)
        }
        Err(_) => reply(StatusCode::NOT_FOUND, "text/plain", vec![]),
    }
}

async fn load(app: &AppHandle, file: &str, url: &str) -> Result<Vec<u8>, Box<dyn Error + Send + Sync>> {
    let dir = app.path().app_cache_dir()?.join("art");
    let target = dir.join(file);
    if let Ok(body) = fs::read(&target) {
        // A data de modificação serve de "último uso" para o descarte.
        let _ = fs::File::options().write(true).open(&target).and_then(|f| f.set_modified(SystemTime::now()));
        return Ok(body);
    }
    let art = app.state::<Art>();
    let _slot = art.slots.acquire().await?;
    let mut response = art.http.get(url).send().await?.error_for_status()?;
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        body.extend_from_slice(&chunk);
        if body.len() > FILE_LIMIT {
            return Err("imagem grande demais".into());
        }
    }
    // Falha ao gravar o cache não impede de mostrar a imagem.
    let part = target.with_extension("part");
    let _ = fs::create_dir_all(&dir)
        .and_then(|()| fs::write(&part, &body))
        .and_then(|()| fs::rename(&part, &target))
        .and_then(|()| trim(&dir, CACHE_LIMIT));
    Ok(body)
}

/// Remove as imagens usadas há mais tempo até caber no limite.
fn trim(dir: &Path, limit: u64) -> std::io::Result<()> {
    let mut files: Vec<_> = fs::read_dir(dir)?
        .flatten()
        .filter_map(|f| {
            f.metadata().ok().map(|m| (m.modified().unwrap_or(SystemTime::UNIX_EPOCH), m.len(), f.path()))
        })
        .collect();
    let mut total: u64 = files.iter().map(|f| f.1).sum();
    files.sort();
    for (_, size, path) in files {
        if total <= limit {
            break;
        }
        fs::remove_file(path)?;
        total -= size;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_kinds_and_plain_names_become_urls() {
        assert!(locate("/splash/Ahri_0").unwrap().1.ends_with("/img/champion/splash/Ahri_0.jpg"));
        assert!(locate("/item/3089").unwrap().1.ends_with("/img/item/3089.png"));
        assert!(locate("/spell/SummonerFlash").unwrap().1.ends_with("/img/spell/SummonerFlash.png"));
        for bad in ["/splash/../../etc", "/splash/a/b", "/outro/Ahri_0", "/splash/", "/splash/%2e%2e", ""] {
            assert!(locate(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn trim_drops_the_least_recently_used() {
        let dir = std::env::temp_dir().join(format!("limiar-art-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for (i, name) in ["antiga", "media", "nova"].iter().enumerate() {
            fs::write(dir.join(name), [0u8; 100]).unwrap();
            let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1000 * (i as u64 + 1));
            fs::File::options().write(true).open(dir.join(name)).unwrap().set_modified(time).unwrap();
        }
        trim(&dir, 200).unwrap();
        assert!(!dir.join("antiga").exists() && dir.join("media").exists() && dir.join("nova").exists());
        fs::remove_dir_all(dir).unwrap();
    }
}
