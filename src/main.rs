use libvips::VipsApp;
use std::path::Path;
use clap::Parser;
use crate::processing::ProcessingOptions;

pub mod gallery;
pub mod processing;
pub mod progress;
pub mod template;

fn main() {
    let options = ProcessingOptions::parse();

    let app = VipsApp::new("sgg", false).expect("Can't init libvips");
    app.concurrency_set(options.concurrency);

    let total = gallery::count_images(&options.input);
    let mut progress = progress::Progress::new(total, options.lines);

    let output_path = Path::new(&options.output);
    template::copy_assets(output_path);

    let album = gallery::process_dir(&options.input, &options, &app, output_path, 0, None, &mut progress);
    progress.finish();
    template::template_album(&album, output_path);
}
