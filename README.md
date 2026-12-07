# sgg

A static photo gallery generator. Point it at a folder of images to produce a self-contained HTML gallery you can serve with any static web server.

## Features

- Converts JPEG (`.jpg`, `.jpeg`), PNG, WebP, TIFF (`.tif`, `.tiff`), HEIC/HEIF, and AVIF images
- Recursively handles nested folders as sub-albums
- Justified photo grid with a PhotoSwipe lightbox and shareable links to individual images
- Dark theme, no external dependencies in output
- Reuses existing processed images and thumbnails on reruns
- Optional album ZIPs and per-photo downloads of original files

## Installation

Requires [libvips](https://www.libvips.org/install.html) to be installed on your system.

```bash
# macOS
brew install vips

# Debian/Ubuntu
sudo apt install libvips-dev
```

Then build from source:

```bash
git clone https://github.com/simhnna/sgg
cd sgg
cargo build --release
# binary is at ./target/release/sgg
```

Run `./target/release/sgg`, or put the binary on your `PATH` to use `sgg` as shown below. If you have [just](https://just.systems/) installed, `just install` builds the release binary and installs it to `~/bin`; pass a directory (e.g. `just install ~/.local/bin`) to choose a different location.

## Usage

```bash
sgg generate --input ~/Pictures --output ~/gallery
```

Serve the output directory. For example, with Python 3 installed, run `python3 -m http.server --bind 127.0.0.1 --directory ~/gallery 8000` and open <http://localhost:8000/>. Use HTTP rather than opening `index.html` directly so the browser can load the lightbox's JavaScript modules.

### Commands

| Command | Description |
|---------|-------------|
| `sgg generate [OPTIONS] --input <DIR> --output <DIR>` | Generate a static photo gallery. |
| `sgg extract-templates <PATH>` | Write all bundled templates and assets to `PATH`, creating the directory if needed. Existing files with the same names are overwritten. |
| `sgg help [COMMAND]` | Show general help or help for a command, e.g. `sgg help generate`. |

Use `-h` / `--help` at the top level or after a command. Use `sgg -V` or `sgg --version` to print the installed version.

### `generate` options

| Option | Default | What it does |
|--------|---------|--------------|
| `-i`, `--input <DIR>` | Required | Read source images from this directory. Subdirectories become sub-albums. |
| `-o`, `--output <DIR>` | Required | Write the gallery to this directory, creating it if needed. Keep it outside the input tree. |
| `-f`, `--format <FORMAT>` | `webp` | Set the format for scaled images and thumbnails. Choose `webp` (`.webp`) or `jpg` (`.jpeg`). Originals are unaffected. |
| `-c`, `--concurrency <THREADS>` | `2` | Set the number of libvips processing threads, e.g. `-c 4`. |
| `--lines` | Off | Print one progress line per image instead of updating a single line in place. Useful when logging to a file. |
| `--zip-originals` | Off | Create `<album>-originals.zip` and link to it from the album page. The ZIP contains the original files from that album, not its sub-albums. |
| `--zip-scaled` | Off | Create `<album>-scaled.zip` and link to it from the album page. The ZIP contains the processed full-size images for that album, not thumbnails. |
| `--download-originals` | Off | Copy source files to each album's `originals/` directory and add an “Original runterladen” button for each photo in the lightbox. Does not require either ZIP option. |
| `--template <DIR>` | Bundled defaults | Use matching files in this directory instead of the bundled templates or assets. See [Customizing templates](#customizing-templates). |
| `--rename-to-numbers` | Off | Name processed images and thumbnails `1.webp`, `2.webp`, etc. instead of using the original file stems. See [Stable image numbering](#stable-image-numbering). |
| `-h`, `--help` | | Show help for `generate`. |

### Examples

Generate JPEGs and write progress as separate lines:

```bash
sgg generate -i ~/Pictures -o ~/gallery --format jpg --concurrency 4 --lines
```

Offer album ZIPs and individual original downloads (the flags can also be used separately):

```bash
sgg generate -i ~/Pictures -o ~/gallery --zip-originals --zip-scaled --download-originals
```

Original downloads include the source files as-is, including any embedded metadata. Turning off a download option removes its links from regenerated pages, but does not delete files already in the output directory. Remove those files before publishing if you no longer want to share them.

### Stable image numbering

```bash
sgg generate -i ~/Pictures -o ~/gallery --rename-to-numbers
```

Each output album stores a mapping from source filenames to numbers in `.sgg-numbers`. Keep these files when rebuilding or moving the gallery, and keep using `--rename-to-numbers` on subsequent runs. New filenames get numbers after the highest assigned number; removed filenames keep their numbers reserved and get them back if they return. Renaming a source file gives it a new number. Photos still appear in source filename order, and original downloads keep their source filenames.

### Deep links to images

The bundled lightbox adds the generated image's filename without its extension to the album URL, e.g. `https://example.com/holiday/#IMG_1234` or `https://example.com/holiday/#7` with `--rename-to-numbers`. Opening that URL opens the lightbox at the matching photo. The “Link kopieren” button copies the URL; on touch devices that support native sharing, “Link teilen” opens the share sheet instead. No flag is needed. Switching between the default and numbered filenames changes these links.

### Customizing templates

Extract the bundled templates to a directory, edit what you want, then pass the directory with `--template`:

```bash
sgg extract-templates ./my-templates
# edit my-templates/album.html.hbs, my-templates/main.css, etc.
sgg generate -i ~/Pictures -o ~/gallery --template ./my-templates
```

Only files present in the template directory override their bundled counterparts — you don't need to include files you haven't changed. Overridable files: `album.html.hbs`, `album.css`, `main.css`, `album.js`, `ps.css`, `ps.esm.min.js`, `ps-light.esm.min.js`, `placeholder.png`.

## Input Structure

Subdirectories become sub-albums. Images at the root level appear on the main page.

```
photos/
  beach.jpg
  mountains.png
  Trip to Rome/
    colosseum.heic
    fountain.jpg
  Family/
    birthday.webp
```

## Output Structure

```
gallery/
  index.html
  static/            — CSS, JS, and other shared assets
  thumbnails/
  beach.webp
  mountains.webp
  Trip to Rome/
    index.html
    thumbnails/
    colosseum.webp
    fountain.webp
  Family/
    index.html
    thumbnails/
    birthday.webp
```

Images are scaled to a maximum of 1280px on the long edge (2560px for panoramas with aspect ratio > 2:1). Thumbnails are 200px (panorama thumbnails scale to 400px height instead). Depending on the flags used, each album can also contain ZIP archives, an `originals/` directory, or a `.sgg-numbers` file.

Reruns reuse existing scaled images and thumbnails by filename and do not remove obsolete files. If you replace a source photo without changing its name, delete its generated image and thumbnail before rerunning. If you enabled `--download-originals`, also delete the copied original: a same-size copy is otherwise reused.
