use libvips::{ops, VipsImage, VipsApp};
use std::path::Path;
use serde::Serialize;
use clap::Parser;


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

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct ProcessingOptions {
    #[arg(short, long, value_name = "INPUT DIRECTORY")]
    pub input: String,
    #[arg(short, long, value_name = "OUTPUT DIRECTORY")]
    pub output: String,
    #[arg(value_enum, short, long, value_name = "jpg | webp", default_value_t = OutputType::Webp)]
    pub format: OutputType,
    #[arg(short, long, value_name = "THREADS", default_value_t = 2)]
    pub concurrency: i32,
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
}


fn output_image_path(input_path: &Path, output_dir: &Path, output_type: OutputType) -> std::path::PathBuf {
    let name = input_path.file_stem().unwrap();
    let mut result_path = output_dir.join(name);
    match output_type {
        OutputType::Jpg => result_path.set_extension("jpeg"),
        OutputType::Webp => result_path.set_extension("webp"),
    };
    result_path
}

fn create_thumbnail(img: &VipsImage, app: &VipsApp, output_type: OutputType, output_dir: &Path, image_path: &Path) {
    let output_path = output_image_path(image_path, output_dir.join("thumbnails").as_path(), output_type);
    if output_path.exists() {
        return;
    }
    match ops::thumbnail_image(img, 200) {
        Ok(result) => save_to_disk(&result, app, output_type, output_path.to_str().unwrap()),
        Err(_) => eprintln!("thumbnail error: {}", app.error_buffer().unwrap()),
    }
}

fn save_to_disk(image: &VipsImage, app: &VipsApp, output_type: OutputType, output_path_str: &str) {
    let res = match output_type {
        OutputType::Jpg => {
            let opts = ops::JpegsaveOptions {
                q: 90,
                ..ops::JpegsaveOptions::default()
            };
            ops::jpegsave_with_opts(image, output_path_str, &opts)
        }
        OutputType::Webp => {
            let opts = ops::WebpsaveOptions {
                q: 90,
                ..ops::WebpsaveOptions::default()
            };
            ops::webpsave_with_opts(image, output_path_str, &opts)
        }
    };
    match res {
        Err(_) => eprintln!("save error: {}", app.error_buffer().unwrap()),
        Ok(_) => println!("saved: {}", output_path_str),
    }
}

pub fn convert_image(file_path: &Path, options: &ProcessingOptions, app: &VipsApp, output_dir: &Path) -> Option<ProcessedImage> {
    let file_path_str = file_path.to_str()?;
    let output_path = output_image_path(file_path, output_dir, options.format);
    let magic_number = 1280i32;

    let mut image = match VipsImage::new_from_file(file_path_str) {
        Ok(img) => img,
        Err(_) => {
            eprintln!("failed to load: {}", file_path_str);
            return None;
        }
    };

    create_thumbnail(&image, app, options.format, output_dir, file_path);

    let orientation = image.get_orientation();
    let is_portrait = matches!(orientation, 5 | 6 | 7 | 8);

    // Fix: use floating-point division (original code used integer division, always producing 0)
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

    if is_portrait {
        println!("{} -> portrait ({})", file_path_str, orientation);
        image = ops::rotate(&image, 90.0).ok()?;
    } else {
        println!("{} -> landscape {}", file_path_str, orientation);
    }

    // Dimensions after rotation, before scaling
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
    };

    if output_path.exists() {
        return Some(result);
    }

    if scale != 1.0 {
        image = ops::resize(&image, scale).ok()?;
    }

    // Fix: was calling save_to_disk AND then duplicating the entire save block below it
    save_to_disk(&image, app, options.format, output_path.to_str()?);

    Some(result)
}
