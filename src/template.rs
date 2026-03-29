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

/// Read a file from the template directory if it exists there, otherwise return the bundled bytes.
fn resolve_asset_str<'a>(name: &str, template_dir: Option<&Path>, bundled: &'a str) -> std::borrow::Cow<'a, str> {
    if let Some(dir) = template_dir {
        let path = dir.join(name);
        if path.exists() {
            match std::fs::read_to_string(&path) {
                Ok(s) => return std::borrow::Cow::Owned(s),
                Err(e) => eprintln!("warning: could not read {}: {}", path.display(), e),
            }
        }
    }
    std::borrow::Cow::Borrowed(bundled)
}

/// Read a binary file from the template directory if it exists there, otherwise return the bundled bytes.
fn resolve_asset_bytes<'a>(name: &str, template_dir: Option<&Path>, bundled: &'a [u8]) -> std::borrow::Cow<'a, [u8]> {
    if let Some(dir) = template_dir {
        let path = dir.join(name);
        if path.exists() {
            match std::fs::read(&path) {
                Ok(b) => return std::borrow::Cow::Owned(b),
                Err(e) => eprintln!("warning: could not read {}: {}", path.display(), e),
            }
        }
    }
    std::borrow::Cow::Borrowed(bundled)
}

pub fn copy_assets(target: &Path, template_dir: Option<&Path>) {
    let asset_path = target.join("static");
    std::fs::create_dir_all(&asset_path).unwrap();

    let write_str = |name: &str, bundled: &str| {
        let content = resolve_asset_str(name, template_dir, bundled);
        std::fs::write(asset_path.join(name), content.as_bytes()).unwrap();
    };
    let write_bytes = |name: &str, bundled: &[u8]| {
        let content = resolve_asset_bytes(name, template_dir, bundled);
        std::fs::write(asset_path.join(name), content.as_ref()).unwrap();
    };

    write_str("album.css", include_str!("./assets/album.css"));
    write_str("album.js", include_str!("./assets/album.js"));
    write_str("main.css", include_str!("./assets/main.css"));
    write_bytes("placeholder.png", include_bytes!("./assets/placeholder.png"));
    write_str("ps-light.esm.min.js", include_str!("./assets/ps-light.esm.min.js"));
    write_str("ps.css", include_str!("./assets/ps.css"));
    write_str("ps.esm.min.js", include_str!("./assets/ps.esm.min.js"));
}

pub fn template_album(album: &AlbumContext, target: &Path, template_dir: Option<&Path>) {
    let bundled = include_str!("./assets/album.html.hbs");
    let templ = resolve_asset_str("album.html.hbs", template_dir, bundled);
    let mut tera = Tera::default();
    tera.add_raw_template("album", &templ).unwrap();
    let target_file = File::create(target.join("index.html")).unwrap();
    tera.render_to("album", &tera::Context::from_serialize(album).unwrap(), target_file).unwrap();
}

/// Extract all bundled templates and assets to `target` directory so users can customize them.
pub fn extract_templates(target: &Path) {
    std::fs::create_dir_all(target).unwrap();

    let write_str = |name: &str, content: &str| {
        std::fs::write(target.join(name), content).unwrap();
    };
    let write_bytes = |name: &str, content: &[u8]| {
        std::fs::write(target.join(name), content).unwrap();
    };

    write_str("album.html.hbs", include_str!("./assets/album.html.hbs"));
    write_str("album.css", include_str!("./assets/album.css"));
    write_str("album.js", include_str!("./assets/album.js"));
    write_str("main.css", include_str!("./assets/main.css"));
    write_bytes("placeholder.png", include_bytes!("./assets/placeholder.png"));
    write_str("ps-light.esm.min.js", include_str!("./assets/ps-light.esm.min.js"));
    write_str("ps.css", include_str!("./assets/ps.css"));
    write_str("ps.esm.min.js", include_str!("./assets/ps.esm.min.js"));
}
