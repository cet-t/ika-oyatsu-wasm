use worker::{Fetch, Response};

use crate::helper::to_anyhow;

async fn send(url: &str) -> anyhow::Result<Response> {
    Fetch::Url(url.parse()?).send().await.map_err(to_anyhow)
}

pub async fn get_text(url: &str) -> anyhow::Result<String> {
    send(url).await?.text().await.map_err(to_anyhow)
}

pub async fn get_bytes(url: &str) -> anyhow::Result<Vec<u8>> {
    let mut resp = send(url).await?;

    let status = resp.status_code();
    if !(200..300).contains(&status) {
        anyhow::bail!("HTTP status {status} for url ({url})");
    }

    resp.bytes().await.map_err(to_anyhow)
}
