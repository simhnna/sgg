

use libvips::{ops, VipsImage, VipsApp};
use std::path::Path;
use serde::Serialize;
use clap::Parser;


#[derive(PartialEq, Clone, Copy,clap::ValueEnum,)]
pub enum OutputType {
    Jpg,
    Webp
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
    #[arg(short, long, value_name="INPUT DIRECTORY")]
    pub input: String,
    #[arg(short, long, value_name="OUTPUT DIRECTORY")]
    pub output: String,
    #[arg(value_enum, short, long, value_name="jpg | webp", default_value_t=OutputType::Webp)]
    pub format: OutputType,
    #[arg(short, long, value_name="THREADS", default_value_t = 2)]
    pub concurrency: i32,
}

#[derive(Serialize)]
pub struct ProcessedImage {
    ratio: f32,
    flex_basis: f32,
    image_width: i32,
    image_height: i32,
    name: String,
    file_name: String,
    thumbnail: String,
}


fn output_image_path<'a>(input_path: &Path, output_dir: &Path, output_type: OutputType) -> std::path::PathBuf {
    let name = input_path.file_stem().unwrap();
    let mut result_path = output_dir.join(name);
    match output_type {
        OutputType::Jpg => result_path.set_extension("jpeg"),
        OutputType::Webp => result_path.set_extension("webp"),
    };
    return result_path;

}

fn create_thumbnail(img: &VipsImage, app: &VipsApp, output_type: OutputType, output_dir: &Path, image_path: &Path) {
    let output_path = output_image_path(image_path, output_dir.join("thumbnails").as_path(), output_type);
    if output_path.exists() {
        return;
    }
    match ops::thumbnail_image(img, 200) {
        Ok(result) => save_to_disk(&result, app, output_type, output_path.to_str().unwrap()),
        Err(_) => println!("error: {}", app.error_buffer().unwrap()),
    }
}

fn save_to_disk(image: &VipsImage, app: &VipsApp, output_type: OutputType, output_path_str: &str) {
    let res = match output_type {
        OutputType::Jpg => {
            let jpg_options = ops::JpegsaveOptions {
                q: 90,
                background: vec![255.0],
                strip: true,
                optimize_coding: true,
                optimize_scans: true,
                interlace: true,
                ..ops::JpegsaveOptions::default()
            };
            ops::jpegsave_with_opts(image, output_path_str,  &jpg_options)
        },
        OutputType::Webp => {
            let webpsave_options = ops::WebpsaveOptions {
                q: 90,
                background: vec![255.0],
                strip: true,
                ..ops::WebpsaveOptions::default()
            };
            ops::webpsave_with_opts(image, output_path_str, &webpsave_options)
        },
    };
    match res {
        Err(_) => println!("error: {}", app.error_buffer().unwrap()),
        Ok(_) => println!("Great Success!")
    }
}

pub fn convert_image<'a>(file_path: &Path, options: &'a ProcessingOptions, app: &'a VipsApp, output_dir: &Path) -> ProcessedImage {
    let file_path_str = file_path.to_str().unwrap();
    let output_path = output_image_path(file_path, output_dir, options.format);
    
    let output_path_str = output_path.to_str().unwrap();

    let magic_number = 1280;

    let mut image = VipsImage::new_from_file(file_path_str).unwrap();
    
    create_thumbnail(&image, app, options.format, output_dir, file_path);
    let mut scale: f64  = 0.0;
    let orientation = image.get_orientation();
    if orientation == 6 || orientation == 8 || orientation == 5 || orientation == 7 {
        println!("{} -> portrait ({})", file_path_str, orientation);
        // portrait
        if image.get_height() > magic_number {
            scale = (magic_number / image.get_height()) as f64;
        }
        image = ops::rotate(&image, 90.0).unwrap();
    } else {
        // square or landscape
        println!("{} -> landscape {}", file_path_str, orientation);

        if image.get_width() > magic_number {
            scale = (magic_number / image.get_width()) as f64;
        }
    }
    let ratio = (image.get_width()) as f32 / (image.get_height() as f32);
    let result = ProcessedImage {
        file_name: output_path.file_name().unwrap().to_str().unwrap().to_owned(),
        ratio: ratio,
        flex_basis: (200) as f32 * ratio,
        image_height: image.get_height(),
        image_width: image.get_width(),
        name: String::from(""),
        thumbnail: String::from("")
    };
    if output_path.exists() {
        return result;
    }

    if scale != 0.0 {
        image = ops::resize(&image, scale).unwrap();
    }

    save_to_disk(&image, app, options.format, output_path_str);
    if options.format == OutputType::Jpg {
        //optional parameters
        let jpg_options = ops::JpegsaveOptions {
            q: 90,
            background: vec![255.0],
            strip: true,
            optimize_coding: true,
            optimize_scans: true,
            interlace: true,
            ..ops::JpegsaveOptions::default()
        };
        match ops::jpegsave_with_opts(&image, output_path_str,  &jpg_options) {
            Err(_) => println!("error: {}", app.error_buffer().unwrap()),
            Ok(_) => println!("Great Success!")
        }

    } else if options.format == OutputType::Webp {
        let webpsave_options = ops::WebpsaveOptions {
            q: 90,
            background: vec![255.0],
            strip: true,
            ..ops::WebpsaveOptions::default()
        };
        match ops::webpsave_with_opts(&image, output_path_str, &webpsave_options) {
            Err(_) => println!("error: {}", app.error_buffer().unwrap()),
            Ok(_) => println!("Great Success!")
        }
    }
    return result;
}