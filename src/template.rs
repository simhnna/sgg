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
    // The ".html" suffix enables Tera's HTML autoescaping, so directory names
    // containing characters like `<`, `&` or `"` are rendered safely.
    tera.add_raw_template("album.html", &templ).unwrap();
    let target_file = File::create(target.join("index.html")).unwrap();
    tera.render_to("album.html", &tera::Context::from_serialize(album).unwrap(), target_file).unwrap();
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

#[cfg(test)]
mod tests {
    use super::*;

    fn image(file_name: &str, ratio: f32) -> ProcessedImage {
        ProcessedImage {
            ratio,
            flex_basis: 200.0 * ratio,
            image_width: 1280,
            image_height: 853,
            name: String::new(),
            file_name: file_name.to_string(),
            thumbnail: file_name.to_string(),
            original: String::new(),
        }
    }

    fn album() -> AlbumContext {
        AlbumContext {
            title: "Holiday".into(),
            parent: "Root".into(),
            archive_originals: "Holiday-originals.zip".into(),
            archive_scaled: String::new(),
            static_prefix: "../static".into(),
            images: vec![image("a.webp", 1.5)],
            albums: vec![AlbumInfo { slug: "beach".into(), title: "beach".into(), cover_image: "1.webp".into() }],
        }
    }

    fn render(album: &AlbumContext, template_dir: Option<&Path>) -> String {
        let dir = tempfile::tempdir().unwrap();
        template_album(album, dir.path(), template_dir);
        std::fs::read_to_string(dir.path().join("index.html")).unwrap()
    }

    #[test]
    fn renders_album_page() {
        let html = render(&album(), None);
        assert!(html.contains("<title>Holiday</title>"));
        assert!(html.contains(r#"<a href="..">Root</a>"#));
        assert!(html.contains(r#"href="../static/main.css""#));
        assert!(html.contains("import PhotoSwipeLightbox from '../static/ps-light.esm.min.js'"));
        assert!(html.contains(r#"<a class="btn" href="Holiday-originals.zip"><svg"#), "originals download button must show the icon");
        assert!(html.contains("Alle Originale als ZIP-Datei runterladen</a>"));
        assert!(html.contains(r#"html: '<svg"#), "lightbox download button must show the icon");
        assert!(!html.contains("Download</a>"), "scaled download button must be hidden when empty");
        assert!(html.contains(r#"src="beach/thumbnails/1.webp""#));
        assert!(html.contains(r#"data-pswp-width="1280" data-pswp-height="853" href="a.webp""#));
        assert!(html.contains("flex-grow: 1.5; flex-basis: 300"));
        assert!(!html.contains("data-original="), "no original link unless enabled");
    }

    #[test]
    fn renders_original_download_link() {
        let mut img = image("a.webp", 1.5);
        img.original = "originals/a b&c.JPG".into();
        let ctx = AlbumContext { images: vec![img], ..album() };
        let html = render(&ctx, None);
        assert!(html.contains(r#"href="a.webp" data-original="originals/a b&amp;c.JPG">"#));
        assert!(html.contains("name: 'download-original'"));
    }

    #[test]
    fn renders_deep_link_support() {
        let html = render(&album(), None);
        assert!(html.contains("name: 'copy-link'"), "lightbox must offer a copy-link button");
        assert!(html.contains("'Link kopieren'") && html.contains("'Link teilen'"));
        assert!(html.contains("navigator.share"), "mobile uses native share sheet");
        assert!(html.contains("lightbox.init();\n        openFromHash();"), "deep link opens lightbox on load");
        assert!(html.contains("addEventListener('hashchange', openFromHash)"));
    }

    #[test]
    fn renders_root_album_without_parent_images_or_buttons() {
        let ctx = AlbumContext {
            parent: String::new(),
            archive_originals: String::new(),
            static_prefix: "./static".into(),
            images: vec![],
            ..album()
        };
        let html = render(&ctx, None);
        assert!(!html.contains(r#"<a href="..">"#));
        assert!(!html.contains("download-btns"));
        assert!(!html.contains("id=\"gallery\""));
        assert!(!html.contains("PhotoSwipeLightbox"));
    }

    #[test]
    fn titles_are_html_escaped() {
        let ctx = AlbumContext {
            title: "a<i>&\"x".into(),
            parent: "<b>Root</b>".into(),
            albums: vec![AlbumInfo { slug: "s&t".into(), title: "<script>".into(), cover_image: String::new() }],
            ..album()
        };
        let html = render(&ctx, None);
        assert!(html.contains("<title>a&lt;i&gt;&amp;&quot;x</title>"), "page title must be escaped");
        assert!(html.contains(r#"<a href="..">&lt;b&gt;Root&lt;/b&gt;</a>"#), "parent breadcrumb must be escaped");
        assert!(html.contains(r#"href="s&amp;t""#), "album slug must be escaped");
        assert!(html.contains("&lt;script&gt;"), "album card title must be escaped");
        assert!(!html.contains("<i>") && !html.contains("<b>") && !html.contains("<script>"));
    }

    #[test]
    fn custom_template_overrides_bundled() {
        let tpl = tempfile::tempdir().unwrap();
        std::fs::write(tpl.path().join("album.html.hbs"), "custom {{ title }} {{ images | length }}").unwrap();
        assert_eq!(render(&album(), Some(tpl.path())), "custom Holiday 1");
    }

    #[test]
    fn extracted_templates_round_trip_through_copy_assets() {
        let tpl = tempfile::tempdir().unwrap();
        extract_templates(tpl.path());
        for f in ["album.html.hbs", "album.css", "album.js", "main.css", "placeholder.png",
                  "ps-light.esm.min.js", "ps.css", "ps.esm.min.js"] {
            assert!(tpl.path().join(f).is_file(), "{f} not extracted");
        }

        std::fs::write(tpl.path().join("main.css"), "/* custom */").unwrap();
        let out = tempfile::tempdir().unwrap();
        copy_assets(out.path(), Some(tpl.path()));
        let static_dir = out.path().join("static");
        assert_eq!(std::fs::read_to_string(static_dir.join("main.css")).unwrap(), "/* custom */");
        assert_eq!(
            std::fs::read_to_string(static_dir.join("album.css")).unwrap(),
            include_str!("./assets/album.css")
        );
        assert_eq!(std::fs::read(static_dir.join("placeholder.png")).unwrap(),
                   include_bytes!("./assets/placeholder.png"));
        assert!(!static_dir.join("album.html.hbs").exists());
    }
}
