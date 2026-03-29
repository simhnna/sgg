use serde::Serialize;
use tera::Tera;
use std::fs::File;
use std::path::Path;

use crate::processing::ProcessedImage;


#[derive(Serialize)]
pub struct AlbumInfo {
    pub slug: String,
    pub title: String,
    pub cover_image: String,
}

#[derive(Serialize)]
pub struct AlbumContext {
    pub title: String,
    /// Parent album title for breadcrumb navigation
    pub parent: String,
    /// Name of downloadable archive of original images (empty = no button)
    pub archive_originals: String,
    /// Name of downloadable archive of scaled images (empty = no button)
    pub archive_scaled: String,
    /// Relative path prefix to the static assets dir (e.g. "static" or "../static")
    pub static_prefix: String,
    pub images: Vec<ProcessedImage>,
    pub albums: Vec<AlbumInfo>,
}

pub fn copy_assets(target: &Path) {
    let asset_path = target.join("static");
    std::fs::create_dir_all(&asset_path).unwrap();
    std::fs::write(asset_path.join("album.css"), include_str!("./assets/album.css")).unwrap();
    std::fs::write(asset_path.join("album.js"), include_str!("./assets/album.js")).unwrap();
    std::fs::write(asset_path.join("main.css"), include_str!("./assets/main.css")).unwrap();
    std::fs::write(asset_path.join("placeholder.png"), include_bytes!("./assets/placeholder.png")).unwrap();
    std::fs::write(asset_path.join("ps-light.esm.min.js"), include_str!("./assets/ps-light.esm.min.js")).unwrap();
    std::fs::write(asset_path.join("ps.css"), include_str!("./assets/ps.css")).unwrap();
    std::fs::write(asset_path.join("ps.esm.min.js"), include_str!("./assets/ps.esm.min.js")).unwrap();
}

pub fn template_album(album: &AlbumContext, target: &Path) {
    let templ = include_str!("./assets/album.html.hbs");
    let mut tera = Tera::default();
    tera.add_raw_template("album", templ).unwrap();
    let target_file = File::create(target.join("index.html")).unwrap();
    tera.render_to("album", &tera::Context::from_serialize(album).unwrap(), target_file).unwrap();
}
