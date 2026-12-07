use libvips::VipsApp;
use std::path::Path;
use clap::{Parser, Subcommand};
use crate::processing::ProcessingOptions;

pub mod gallery;
pub mod numbering;
pub mod processing;
pub mod progress;
pub mod template;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Generate a static photo gallery
    Generate(ProcessingOptions),
    /// Extract bundled templates and assets to a directory for customization
    ExtractTemplates {
        /// Directory to write templates into (will be created if it doesn't exist)
        path: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Generate(options) => {
            let app = VipsApp::new("sgg", false).expect("Can't init libvips");
            app.concurrency_set(options.concurrency);

            let total = gallery::count_images(&options.input);
            let mut progress = progress::Progress::new(total, options.lines);

            let output_path = Path::new(&options.output);
            let template_dir = options.template.as_deref().map(Path::new);
            template::copy_assets(output_path, template_dir);

            let album = gallery::process_dir(&options.input, &options, &app, output_path, 0, None, &mut progress);
            progress.finish();
            template::template_album(&album, output_path, template_dir);
        }
        Command::ExtractTemplates { path } => {
            let target = Path::new(&path);
            template::extract_templates(target);
            println!("Templates extracted to: {}", target.display());
            println!("Pass the directory with --template <dir> when generating a gallery.");
        }
    }
}
