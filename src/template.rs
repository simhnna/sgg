
use serde::Serialize;
use tera::Tera;
use tera::Context;
use std::fs::File;
use std::path::Path;

use crate::processing::ProcessedImage;



#[derive(Serialize)]
pub struct AlbumContext {
    pub title: String,
    // parent album name
    pub parent: String,
    // name of archive including ending
    pub archive_name: String,
    pub images: Vec<ProcessedImage>,
    pub albums: Vec<ImageContext>,
}

#[derive(Serialize)]
pub struct ImageContext {
    ratio: String,
    flex_basis: f32,
    image_width: i32,
    image_height: i32,
    name: String,
    file_name: String,
    thumbnail: String,
}

fn copy_assets(target: &Path) {
    let asset_path = target.join("static");
    std::fs::create_dir_all(asset_path.clone()).unwrap();
    std::fs::write(asset_path.join("album.css"), include_str!("./assets/album.css")).unwrap();
    std::fs::write(asset_path.join("album.js"), include_str!("./assets/album.js")).unwrap();
    std::fs::write(asset_path.join("main.css"), include_str!("./assets/main.css")).unwrap();
    std::fs::write(asset_path.join("placeholder.png"), include_bytes!("./assets/placeholder.png")).unwrap();
    std::fs::write(asset_path.join("ps-light.esm.min.js"), include_str!("./assets/ps-light.esm.min.js")).unwrap();
    std::fs::write(asset_path.join("ps.css"), include_str!("./assets/ps.css")).unwrap();
    std::fs::write(asset_path.join("ps.esm.min.js"), include_str!("./assets/ps.esm.min.js")).unwrap();
}

pub fn template_album(album: AlbumContext, target: &Path) {
    copy_assets(target);
    let templ = include_str!("./assets/album.html.hbs");
    let mut tera = Tera::default();
    tera.add_raw_template("album", templ).unwrap();
    let mut context = Context::new();
    context.insert("title", "Hello world");
    context.insert("parent", "");
    context.insert("archive_name", "");
    let a: [String; 0] = [];
    context.insert("albums", &a);
    context.insert("images", &a);
    // let context = AlbumContext {
    //     title: "Hello World".to_string(),
    //     parent: "".to_string(),
    //     archive_name: "archive".to_string(),
    //     images: &[],
    //     albums: &[]
    // };
    let target_file = File::create(target.join("index.html")).unwrap();
    tera.render_to("album", &Context::from_serialize(album).unwrap(), target_file).unwrap();
}