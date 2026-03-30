use std::{fs, io::Write, path::{Path, PathBuf}};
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
        archive_originals: String::new(),
        archive_scaled: String::new(),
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
        template::template_album(&sub_album, &subdir_output, options.template.as_deref().map(std::path::Path::new));

        let cover_image = sub_album.images.first()
            .map(|img| img.file_name.clone())
            .unwrap_or_default();

        album.albums.push(template::AlbumInfo {
            title: slug.clone(),
            slug,
            cover_image,
        });
    }

    let mut original_image_files: Vec<PathBuf> = Vec::new();

    let image_files: Vec<_> = files.into_iter().filter(|e| is_image_file(&e.path())).collect();
    for (index, entry) in image_files.into_iter().enumerate() {
        let file_path = entry.path();
        if options.zip_originals {
            original_image_files.push(file_path.clone());
        }
        let path_str = file_path.to_str().unwrap_or("").to_string();
        progress.start(&path_str);
        let img = processing::convert_image(file_path.as_path(), options, app, output_path, index + 1);
        progress.stop(&path_str);
        if let Some(img) = img {
            album.images.push(img);
        }
    }

    if options.zip_originals && !original_image_files.is_empty() {
        let zip_name = format!("{}-originals.zip", dir_name);
        progress.status(&format!("creating {}", zip_name));
        create_zip(&original_image_files, &output_path.join(&zip_name));
        progress.clear_status();
        album.archive_originals = zip_name;
    }

    if options.zip_scaled && !album.images.is_empty() {
        let zip_name = format!("{}-scaled.zip", dir_name);
        let scaled_paths: Vec<PathBuf> = album.images.iter()
            .map(|img| output_path.join(&img.file_name))
            .collect();
        progress.status(&format!("creating {}", zip_name));
        create_zip(&scaled_paths, &output_path.join(&zip_name));
        progress.clear_status();
        album.archive_scaled = zip_name;
    }

    album
}

fn create_zip(file_paths: &[PathBuf], zip_path: &Path) {
    let zip_file = match fs::File::create(zip_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error creating zip {}: {}", zip_path.display(), e);
            return;
        }
    };
    let mut zip = zip::ZipWriter::new(zip_file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored);

    for path in file_paths {
        let file_name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        if let Err(e) = zip.start_file(&file_name, options) {
            eprintln!("zip error for {}: {}", file_name, e);
            continue;
        }
        match fs::read(path) {
            Ok(data) => { let _ = zip.write_all(&data); }
            Err(e) => eprintln!("read error for {}: {}", path.display(), e),
        }
    }
    let _ = zip.finish();
}
