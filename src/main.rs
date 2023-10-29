use libvips::VipsApp;
pub mod template;
pub mod processing;
use std::{fs, path::Path};
use clap::Parser;
use crate::processing::ProcessingOptions;


fn main() {
    let options = ProcessingOptions::parse();
    println!("{} -> {} ({}) ({})", options.input, options.output, options.concurrency, options.format);
    
    let app = VipsApp::new("sgg", false).expect("Can't init libvips");
    app.concurrency_set(options.concurrency);
    let album = process_dir(&options.input, &options, &app, Path::new(&options.output));

    template::template_album(album, Path::new(&options.output));
}


fn process_dir(path: &str, options: &processing::ProcessingOptions, app: &VipsApp, output_path: &std::path::Path) -> template::AlbumContext {
    let paths = fs::read_dir(path).unwrap();
    let mut album = template::AlbumContext{
        title: String::from("Foo"),
        archive_name: String::from(""),
        images: Vec::new(),
        parent: String::from(""),
        albums: Vec::new(),
    };

    // create thumbnail dir
    fs::create_dir_all(output_path.join("thumbnails")).unwrap();

    for path in paths {
        match path {
            Ok(entry) => {
                let metadata = entry.metadata().unwrap();
                if metadata.is_dir() {
                    process_dir(entry.path().to_str().unwrap(), options, app, output_path.join(entry.file_name()).as_path());
                } else if metadata.is_file() {
                    let img = processing::convert_image(entry.path().as_path(), &options, &app, output_path);
                    album.images.push(img);
                    
                }
            },
            Err(err) => {
                print!("{}", err);
            }
        }
    }
    return album;
    
}