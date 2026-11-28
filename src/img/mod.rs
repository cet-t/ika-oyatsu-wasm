use std::io::Cursor;

use image::{
    DynamicImage, GenericImage, GenericImageView, ImageBuffer, ImageFormat, Rgba,
    imageops::FilterType,
};
use worker::{Env, HttpMetadata};

use crate::helper::to_anyhow;

const BACKGROUND: Rgba<u8> = Rgba([0, 0, 0, 0xff]);

const BUCKET: &str = "IMAGES";
const KEY_PREFIX: &str = "imgs/res";

fn file_name(url: &str) -> anyhow::Result<String> {
    let s = url
        .split("/")
        .last()
        .ok_or(anyhow::anyhow!("no file name in url"))?;
    let q = s.split("?").collect::<Vec<_>>();
    let name = q.first().ok_or(anyhow::anyhow!("no file name in url"))?;

    Ok(if name.contains('.') {
        name.to_string()
    } else {
        format!("{name}.png")
    })
}

fn combined_name(url0: &str, url1: &str) -> anyhow::Result<String> {
    Ok(format!("{}_{}.png", file_name(url0)?, file_name(url1)?))
}

async fn download(url: &str) -> anyhow::Result<DynamicImage> {
    let bytes = crate::fetch::get_bytes(url).await?;
    Ok(image::load_from_memory(&bytes)?)
}

fn trim_img(raw_img: DynamicImage, w_map: impl FnOnce(u32) -> u32) -> DynamicImage {
    let (w, h) = raw_img.dimensions();
    raw_img.resize_to_fill(w_map(w), h, FilterType::Nearest)
}

fn combine2(
    img0: &DynamicImage,
    img1: &DynamicImage,
) -> anyhow::Result<ImageBuffer<Rgba<u8>, Vec<u8>>> {
    let (w, h) = img0.dimensions();

    let mut out = ImageBuffer::from_pixel(w * 2, h, BACKGROUND);
    out.copy_from(img0, 0, 0)?;
    out.copy_from(img1, w, 0)?;
    Ok(out)
}

async fn combine(url0: &str, url1: &str) -> anyhow::Result<Vec<u8>> {
    let img0 = trim_img(download(url0).await?, |w| w / 2);
    let img1 = trim_img(download(url1).await?, |w| w / 2);

    let res = combine2(&img0, &img1)?;

    let mut png = Vec::new();
    res.write_to(&mut Cursor::new(&mut png), ImageFormat::Png)?;

    Ok(png)
}

pub async fn ensure_combined(env: &Env, url0: &str, url1: &str) -> anyhow::Result<String> {
    let name = combined_name(url0, url1)?;
    let key = format!("{KEY_PREFIX}/{name}");

    let bucket = env.bucket(BUCKET).map_err(to_anyhow)?;

    if bucket.head(&key).await.map_err(to_anyhow)?.is_none() {
        let png = combine(url0, url1).await?;
        bucket
            .put(&key, png)
            .http_metadata(HttpMetadata {
                content_type: Some("image/png".to_owned()),
                ..Default::default()
            })
            .execute()
            .await
            .map_err(to_anyhow)?;
    }

    Ok(name)
}

pub async fn load_combined(env: &Env, name: &str) -> anyhow::Result<Option<Vec<u8>>> {
    let bucket = env.bucket(BUCKET).map_err(to_anyhow)?;

    let Some(object) = bucket
        .get(format!("{KEY_PREFIX}/{name}"))
        .execute()
        .await
        .map_err(to_anyhow)?
    else {
        return Ok(None);
    };

    let Some(body) = object.body() else {
        return Ok(None);
    };

    Ok(Some(body.bytes().await.map_err(to_anyhow)?))
}
