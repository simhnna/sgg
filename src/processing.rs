use libvips::{ops, VipsImage, VipsApp};
use std::path::Path;
use serde::Serialize;
use clap::Args;


#[derive(PartialEq, Clone, Copy, clap::ValueEnum)]
pub enum OutputType {
    Jpg,
    Webp,
}

impl std::fmt::Display for OutputType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OutputType::Jpg => write!(f, "jpg"),
            OutputType::Webp => write!(f, "webp"),
        }
    }
}

#[derive(Args)]
pub struct ProcessingOptions {
    #[arg(short, long, value_name = "INPUT DIRECTORY")]
    pub input: String,
    #[arg(short, long, value_name = "OUTPUT DIRECTORY")]
    pub output: String,
    #[arg(value_enum, short, long, value_name = "jpg | webp", default_value_t = OutputType::Webp)]
    pub format: OutputType,
    #[arg(short, long, value_name = "THREADS", default_value_t = 2)]
    pub concurrency: i32,
    /// Print one line per image instead of updating in place
    #[arg(long)]
    pub lines: bool,
    /// Generate a zip archive of original images for each album
    #[arg(long)]
    pub zip_originals: bool,
    /// Generate a zip archive of scaled images for each album
    #[arg(long)]
    pub zip_scaled: bool,
    /// Copy original images to `originals/` in each album and show a per-image download button
    #[arg(long)]
    pub download_originals: bool,
    /// Directory containing custom templates/assets to override bundled defaults
    #[arg(long, value_name = "TEMPLATE DIRECTORY")]
    pub template: Option<String>,
    /// Rename output files to numbers (1.webp, 2.webp, …). Numbers stay stable across runs
    /// (stored in `.sgg-numbers` per album), so links to images keep working.
    #[arg(long)]
    pub rename_to_numbers: bool,
}

#[derive(Serialize)]
pub struct ProcessedImage {
    pub ratio: f32,
    pub flex_basis: f32,
    pub image_width: i32,
    pub image_height: i32,
    pub name: String,
    pub file_name: String,
    pub thumbnail: String,
    /// Relative path to the downloadable original image (empty = no download button)
    pub original: String,
}


fn output_image_path(input_path: &Path, output_dir: &Path, output_type: OutputType, index: Option<usize>) -> std::path::PathBuf {
    let stem: std::ffi::OsString = match index {
        Some(n) => n.to_string().into(),
        None => input_path.file_stem().unwrap().to_owned(),
    };
    let mut result_path = output_dir.join(stem);
    match output_type {
        OutputType::Jpg => result_path.set_extension("jpeg"),
        OutputType::Webp => result_path.set_extension("webp"),
    };
    result_path
}

fn create_thumbnail(img: &VipsImage, app: &VipsApp, output_type: OutputType, output_dir: &Path, image_path: &Path, number: Option<usize>, reuse_existing: bool) {
    let output_path = output_image_path(image_path, output_dir.join("thumbnails").as_path(), output_type, number);
    if reuse_existing && output_path.exists() {
        return;
    }
    // For panoramas (aspect ratio > 2:1), scale by height so the thumbnail isn't tiny.
    // thumbnail_image fits the longest side to the given size, so a wide panorama would
    // produce a tiny thumbnail; instead use resize to scale by height.
    let aspect = img.get_width() as f64 / img.get_height() as f64;
    let result = if aspect > 2.0 {
        let scale = 400.0 / img.get_height() as f64;
        ops::resize(img, scale)
    } else {
        ops::thumbnail_image(img, 200)
    };
    match result {
        Ok(result) => save_to_disk(&result, app, output_type, output_path.to_str().unwrap()),
        Err(_) => eprintln!("thumbnail error: {}", app.error_buffer().unwrap()),
    }
}

fn save_to_disk(image: &VipsImage, app: &VipsApp, output_type: OutputType, output_path_str: &str) {
    // Use libvips's filename-option syntax (e.g. "out.webp[Q=90]") to set quality
    // without going through the options structs, which contain fields (target-size)
    // that older libvips builds don't recognise.
    let path_with_opts = match output_type {
        OutputType::Jpg => format!("{}[Q=90,interlace,strip]", output_path_str),
        OutputType::Webp => format!("{}[Q=90,strip]", output_path_str),
    };
    if image.image_write_to_file(&path_with_opts).is_err() {
        eprintln!("save error: {}", app.error_buffer().unwrap());
    }
}

/// Convert one image into `output_dir`.
///
/// `number` names the output `{number}.{ext}` instead of using the source file
/// stem. Existing output files are only reused (not reprocessed) when
/// `reuse_existing` is set, i.e. when they are known to belong to this source.
pub fn convert_image(file_path: &Path, options: &ProcessingOptions, app: &VipsApp, output_dir: &Path, number: Option<usize>, reuse_existing: bool) -> Option<ProcessedImage> {
    let file_path_str = file_path.to_str()?;
    let output_path = output_image_path(file_path, output_dir, options.format, number);
    let image = match VipsImage::new_from_file(file_path_str) {
        Ok(img) => img,
        Err(_) => {
            eprintln!("failed to load: {}", file_path_str);
            return None;
        }
    };

    // Apply EXIF orientation so the image is physically rotated/flipped before
    // any further processing or stripping of metadata.
    let mut image = ops::autorot(&image).unwrap_or(image);

    create_thumbnail(&image, app, options.format, output_dir, file_path, number, reuse_existing);

    // After autorot the dimensions already reflect the correct orientation.
    let is_portrait = image.get_height() > image.get_width();

    // Use a larger cap for panoramas (aspect > 2:1) so they retain more detail.
    let aspect = image.get_width() as f64 / image.get_height() as f64;
    let magic_number = if !is_portrait && aspect > 2.0 { 2560i32 } else { 1280i32 };

    let scale: f64 = if is_portrait {
        if image.get_height() > magic_number {
            magic_number as f64 / image.get_height() as f64
        } else {
            1.0
        }
    } else {
        if image.get_width() > magic_number {
            magic_number as f64 / image.get_width() as f64
        } else {
            1.0
        }
    };

    // Dimensions before scaling
    let rotated_width = image.get_width();
    let rotated_height = image.get_height();
    let ratio = rotated_width as f32 / rotated_height as f32;

    // Final dimensions for PhotoSwipe metadata
    let (final_width, final_height) = if scale != 1.0 {
        (
            (rotated_width as f64 * scale).round() as i32,
            (rotated_height as f64 * scale).round() as i32,
        )
    } else {
        (rotated_width, rotated_height)
    };

    let file_name = output_path.file_name()?.to_str()?.to_owned();

    let result = ProcessedImage {
        ratio,
        flex_basis: 200.0_f32 * ratio,
        image_width: final_width,
        image_height: final_height,
        name: String::new(),
        thumbnail: file_name.clone(),
        file_name,
        original: String::new(),
    };

    if reuse_existing && output_path.exists() {
        return Some(result);
    }

    if scale != 1.0 {
        image = ops::resize(&image, scale).ok()?;
    }

    // Fix: was calling save_to_disk AND then duplicating the entire save block below it
    save_to_disk(&image, app, options.format, output_path.to_str()?);

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::OnceLock;

    /// Initialise libvips once per test process. `VipsApp`'s Drop calls
    /// `vips_shutdown`, so the instance is kept alive for the whole run.
    /// Tests must call this *before* any other libvips operation: using libvips
    /// while another test thread is still initialising it segfaults.
    fn app() -> &'static VipsApp {
        static APP: OnceLock<VipsApp> = OnceLock::new();
        APP.get_or_init(|| VipsApp::new("sgg-test", false).expect("init libvips"))
    }

    fn options(format: OutputType, rename_to_numbers: bool) -> ProcessingOptions {
        ProcessingOptions {
            input: String::new(),
            output: String::new(),
            format,
            concurrency: 1,
            lines: true,
            zip_originals: false,
            zip_scaled: false,
            download_originals: false,
            template: None,
            rename_to_numbers,
        }
    }

    fn make_image(dir: &Path, name: &str, w: i32, h: i32) -> std::path::PathBuf {
        let path = dir.join(name);
        let img = ops::black(w, h).unwrap();
        img.image_write_to_file(path.to_str().unwrap()).unwrap();
        path
    }

    fn dims(path: &Path) -> (i32, i32) {
        let img = VipsImage::new_from_file(path.to_str().unwrap()).unwrap();
        (img.get_width(), img.get_height())
    }

    #[test]
    fn output_path_uses_stem_or_index() {
        let out = Path::new("/out");
        assert_eq!(output_image_path(Path::new("/in/photo.JPG"), out, OutputType::Webp, None), Path::new("/out/photo.webp"));
        assert_eq!(output_image_path(Path::new("/in/photo.png"), out, OutputType::Jpg, None), Path::new("/out/photo.jpeg"));
        assert_eq!(output_image_path(Path::new("/in/photo.png"), out, OutputType::Webp, Some(7)), Path::new("/out/7.webp"));
    }

    #[test]
    fn scales_images_and_thumbnails() {
        let app = app();
        let input = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(out.path().join("thumbnails")).unwrap();

        // (name, input size, expected output size, expected thumbnail size)
        let cases = [
            ("landscape.png", (3000, 2000), (1280, 853), (200, 133)),
            ("portrait.png", (800, 1600), (640, 1280), (100, 200)),
            ("small.png", (1000, 1000), (1000, 1000), (200, 200)),
            ("pano.png", (6000, 1000), (2560, 427), (2400, 400)),
        ];
        for (name, (w, h), expected, expected_thumb) in cases {
            let src = make_image(input.path(), name, w, h);
            let result = convert_image(&src, &options(OutputType::Webp, false), app, out.path(), None, true).unwrap();
            let stem = name.trim_end_matches(".png");
            let file_name = format!("{stem}.webp");
            assert_eq!(result.file_name, file_name);
            assert_eq!((result.image_width, result.image_height), expected, "{name} metadata");
            assert_eq!(dims(&out.path().join(&file_name)), expected, "{name} output");
            assert_eq!(dims(&out.path().join("thumbnails").join(&file_name)), expected_thumb, "{name} thumbnail");
            assert!((result.ratio - w as f32 / h as f32).abs() < 1e-6);
            assert!((result.flex_basis - 200.0 * result.ratio).abs() < 1e-3);
        }
    }

    #[test]
    fn jpg_output_and_numeric_renaming() {
        let app = app();
        let input = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(out.path().join("thumbnails")).unwrap();
        let src = make_image(input.path(), "photo.png", 400, 300);

        let result = convert_image(&src, &options(OutputType::Jpg, true), app, out.path(), Some(3), false).unwrap();
        assert_eq!(result.file_name, "3.jpeg");
        let loaded = VipsImage::new_from_file(out.path().join("3.jpeg").to_str().unwrap()).unwrap();
        assert_eq!((loaded.get_width(), loaded.get_height()), (400, 300));
        assert!(out.path().join("thumbnails/3.jpeg").is_file());
    }

    #[test]
    fn existing_output_is_not_reprocessed() {
        let app = app();
        let input = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(out.path().join("thumbnails")).unwrap();
        let src = make_image(input.path(), "photo.png", 400, 300);
        std::fs::write(out.path().join("photo.webp"), b"cached").unwrap();

        let result = convert_image(&src, &options(OutputType::Webp, false), app, out.path(), None, true).unwrap();
        assert_eq!((result.image_width, result.image_height), (400, 300));
        assert_eq!(std::fs::read(out.path().join("photo.webp")).unwrap(), b"cached");

        // Numbered output is reused only when it is known to belong to this source.
        std::fs::write(out.path().join("4.webp"), b"cached").unwrap();
        convert_image(&src, &options(OutputType::Webp, true), app, out.path(), Some(4), true).unwrap();
        assert_eq!(std::fs::read(out.path().join("4.webp")).unwrap(), b"cached");
        convert_image(&src, &options(OutputType::Webp, true), app, out.path(), Some(4), false).unwrap();
        assert_eq!(dims(&out.path().join("4.webp")), (400, 300), "stale numbered output must be overwritten");
    }

    #[test]
    fn unreadable_input_returns_none() {
        let app = app();
        let input = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        let bogus = input.path().join("broken.jpg");
        std::fs::write(&bogus, b"not an image").unwrap();
        assert!(convert_image(&bogus, &options(OutputType::Webp, false), app, out.path(), None, true).is_none());
    }
}
