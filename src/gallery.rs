use std::{fs, path::Path};
use libvips::VipsApp;
use crate::processing::{self, ProcessingOptions};
use crate::progress::Progress;
use crate::template;

pub fn is_image_file(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .as_deref(),
        Some("jpg") | Some("jpeg") | Some("png") | Some("webp")
            | Some("tiff") | Some("tif") | Some("heic") | Some("heif") | Some("avif")
    )
}

pub fn count_images(path: &str) -> usize {
    let entries = match fs::read_dir(path) {
        Ok(rd) => rd.filter_map(|r| r.ok()).collect::<Vec<_>>(),
        Err(_) => return 0,
    };
    let mut count = 0;
    for entry in entries {
        if let Ok(meta) = entry.metadata() {
            if meta.is_dir() {
                count += count_images(entry.path().to_str().unwrap_or(""));
            } else if meta.is_file() && is_image_file(&entry.path()) {
                count += 1;
            }
        }
    }
    count
}

pub fn process_dir(
    path: &str,
    options: &ProcessingOptions,
    app: &VipsApp,
    output_path: &Path,
    depth: usize,
    parent_title: Option<&str>,
    progress: &mut Progress,
) -> template::AlbumContext {
    let dir_name = Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Gallery")
        .to_string();

    // Build relative path from this page's directory back to the static assets root.
    // Must start with "./" or "../" so ES module imports treat it as a relative URL
    // (bare specifiers like "static/foo.js" are not valid in import statements).
    let static_prefix = if depth == 0 {
        "./static".to_string()
    } else {
        format!("{}static", "../".repeat(depth))
    };

    let mut album = template::AlbumContext {
        title: dir_name.clone(),
        archive_name: String::new(),
        images: Vec::new(),
        parent: parent_title.unwrap_or("").to_string(),
        albums: Vec::new(),
        static_prefix,
    };

    fs::create_dir_all(output_path.join("thumbnails")).unwrap();

    let mut entries: Vec<fs::DirEntry> = match fs::read_dir(path) {
        Ok(rd) => rd.filter_map(|r| r.ok()).collect(),
        Err(e) => {
            eprintln!("error reading {}: {}", path, e);
            return album;
        }
    };
    entries.sort_by_key(|e| e.file_name());

    let mut subdirs: Vec<fs::DirEntry> = Vec::new();
    let mut files: Vec<fs::DirEntry> = Vec::new();
    for entry in entries {
        if let Ok(meta) = entry.metadata() {
            if meta.is_dir() {
                subdirs.push(entry);
            } else if meta.is_file() {
                files.push(entry);
            }
        }
    }

    for entry in subdirs {
        let slug = match entry.file_name().to_str() {
            Some(s) => s.to_string(),
            None => continue,
        };
        let subdir_output = output_path.join(&slug);
        fs::create_dir_all(&subdir_output).unwrap();

        let sub_album = process_dir(
            entry.path().to_str().unwrap(),
            options,
            app,
            &subdir_output,
            depth + 1,
            Some(&dir_name),
            progress,
        );
        template::template_album(&sub_album, &subdir_output);

        let cover_image = sub_album.images.first()
            .map(|img| img.file_name.clone())
            .unwrap_or_default();

        album.albums.push(template::AlbumInfo {
            title: slug.clone(),
            slug,
            cover_image,
        });
    }

    for entry in files {
        if !is_image_file(&entry.path()) {
            continue;
        }
        let file_path = entry.path();
        let path_str = file_path.to_str().unwrap_or("").to_string();
        progress.start(&path_str);
        let img = processing::convert_image(file_path.as_path(), options, app, output_path);
        progress.stop(&path_str);
        if let Some(img) = img {
            album.images.push(img);
        }
    }

    album
}
