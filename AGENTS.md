# rusty-sgg — Static Gallery Generator

Rust CLI that converts image directories into static HTML photo galleries.

## Build & Run

```bash
cargo build --release
cargo run -- generate -i <input_dir> -o <output_dir> [options]
cargo run -- extract-templates <dir>
```

## CLI Commands

### `generate`

| Flag | Short | Default | Description |
|------|-------|---------|-------------|
| `--input` | `-i` | required | Input directory of images |
| `--output` | `-o` | required | Output directory for generated gallery |
| `--format` | `-f` | `webp` | Output image format: `jpg` or `webp` |
| `--concurrency` | `-c` | `2` | Number of libvips processing threads |
| `--lines` | | false | Print one line per image instead of updating in place |
| `--zip-originals` | | false | Create `{album}-originals.zip` per album with original images |
| `--zip-scaled` | | false | Create `{album}-scaled.zip` per album with processed images |
| `--download-originals` | | false | Copy originals to `{album}/originals/` and show a per-image "Original runterladen" button in the lightbox |
| `--template` | | | Directory of custom templates/assets overriding bundled defaults |
| `--rename-to-numbers` | | false | Name output files `1.webp`, `2.webp`, … using stable per-album numbers from `.sgg-numbers` |

### `extract-templates <path>`

Writes all bundled templates and assets to `<path>`. Files present in that directory are used instead of their bundled counterparts when passed via `--template`.

## Project Structure

```
src/
  main.rs          — Entry point: parse args, init libvips, run pipeline
  processing.rs    — ProcessingOptions (clap), ProcessedImage, image scaling/conversion
  gallery.rs       — Directory traversal, image processing loop, zip creation
  template.rs      — AlbumContext/AlbumInfo structs, Tera HTML rendering, asset copying
  numbering.rs     — Stable per-album numbers for --rename-to-numbers (`.sgg-numbers`: `number<TAB>source name`)
  progress.rs      — CLI spinner/counter with in-place update or line-per-image mode
  assets/
    album.html.hbs — Tera template for each gallery page
    album.css      — Justified photo grid, album card grid
    main.css       — Dark theme CSS variables, header, .btn styles
    album.js       — Image fade-in on load
    ps*.js/css     — PhotoSwipe lightbox library (bundled)
    placeholder.png
```

## Key Architecture

- **Image processing:** libvips. Scales images to max 1280px; thumbnails at 200px saved to `thumbnails/`.
- **Supported input formats:** jpg, jpeg, png, webp, tiff, tif, heic, heif, avif
- **Output formats:** webp (default, Q=90) or jpg (Q=90, interlaced)
- **Template engine:** Tera (Handlebars-like syntax)
- **Static assets** are written once to `output/static/`; nested albums reference them via `../static`, `../../static`, etc. (ES module imports require relative paths with `./` or `../` prefix)
- **Deep links:** the lightbox keeps `#<file stem>` (e.g. `#IMG_1234`) in the URL via `history.replaceState`; on load/`hashchange` a matching fragment opens the lightbox at that image. A "Link kopieren" top-bar button copies the URL (clipboard API → `execCommand` → `prompt` fallback); on coarse-pointer devices with `navigator.share` it's "Link teilen" and opens the native share sheet. Pure JS in `album.html.hbs`, always on.
- **Caching:** processing skips files that already exist in output (with `--rename-to-numbers`: only for numbers loaded from `.sgg-numbers`, since a fresh number's file may be stale)
- **Stable numbering:** with `--rename-to-numbers`, numbers are assigned up front per album and persisted in `{album}/.sgg-numbers`; existing entries never change, new files get max+1, removed files keep their number reserved. Display order stays sorted by source file name.

## Output Structure

```
output/
  index.html
  static/          — shared CSS/JS assets (root only)
  thumbnails/      — 200px thumbnails for root images
  image1.webp
  album-name-originals.zip   — if --zip-originals
  album-name-scaled.zip      — if --zip-scaled
  originals/                 — original images, if --download-originals
  subfolder/
    index.html
    thumbnails/
    photo.webp
    ...
```

## AlbumContext (data passed to template)

```rust
AlbumContext {
    title: String,            // directory name
    parent: String,           // parent album title (empty at root)
    archive_originals: String, // zip filename or empty
    archive_scaled: String,    // zip filename or empty
    static_prefix: String,    // e.g. "./static" or "../../static"
    images: Vec<ProcessedImage>,
    albums: Vec<AlbumInfo>,   // sub-albums with cover image
}
```

## Dependencies

- `clap 4.6` — CLI parsing (derive feature)
- `libvips 2.3` — image processing
- `serde 1` — serialization for template context
- `tera 2` — HTML templating
- `zip 9` — zip archive creation for download feature
- `tempfile 3` (dev) — temp dirs for tests

## Tests

`cargo test` — unit tests live in `#[cfg(test)]` modules in `gallery.rs`, `template.rs`, `processing.rs`.
libvips tests must call the shared `app()` helper before any libvips op (concurrent use during init segfaults).
