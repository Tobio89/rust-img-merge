use ril::{Image, Rgba};
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::time::Instant;

use crate::app;

struct DZIDimensions {
    cols: u32,
    rows: u32,
    zoom_levels: u32,
}

pub fn do_dzi_split_mode(cli: app::DZISplitModeArgs) {
    println!("Doing DZI split mode...");

    let input_image_exists = Path::new(&cli.input_image).exists();

    if !input_image_exists {
        panic!("Input image does not exist.");
    }

    if cli.filter_smoothing {
        println!("Using bilinear scaling algorithm...");
    } else {
        println!("Using nearest neighbor scaling algorithm...");
    }

    println!("Loading image...");
    // get a time stamp of when this starts:
    let start_time = Instant::now();
    let loaded_image: Image<Rgba> = Image::open(cli.input_image).expect("Error loading image: ");

    let end_time = Instant::now();
    println!("Image loaded in {:?}", end_time.duration_since(start_time));

    let height = loaded_image.height();
    let width = loaded_image.width();

    let tile_size = cli.tile_size;
    let output_folder = cli.output_folder;
    let output_file_stem = cli.output_file_stem;
    let layer_to_prepare = cli.layer_to_prepare;
    let should_generate_metadata_file = cli.generate_metadata_file;
    let should_use_bilinear_filtering = cli.filter_smoothing;

    // let width_left = width % tile_size;
    // let height_left = height % tile_size;
    let cols = {
        if width % tile_size == 0 {
            width / tile_size
        } else {
            width / tile_size + 1
        }
    };
    let rows = {
        if height % tile_size == 0 {
            height / tile_size
        } else {
            height / tile_size + 1
        }
    };

    let dzi_dimensions = DZIDimensions {
        cols,
        rows,
        zoom_levels: calculate_zoom_levels(height, width, tile_size),
    };

    if layer_to_prepare == 0 || layer_to_prepare == dzi_dimensions.zoom_levels {
        println!("Preparing layer {}...", dzi_dimensions.zoom_levels);
        let start_time = Instant::now();
        prepare_first_layer(
            &loaded_image,
            tile_size,
            &dzi_dimensions,
            &output_folder,
            &output_file_stem,
        );
        let end_time = Instant::now();
        println!(
            "Layer {} prepared in {:?}",
            dzi_dimensions.zoom_levels,
            end_time.duration_since(start_time)
        );
    }

    /*

    RIL has a get_pixel method.
    This means that after loading the image, I can work out what pixels will be in each tile, and map that.
    It means I can go tile-by-tile. It should also mean I can handle the weird left-over pixels well.

    After the initial split, I should discard the heavy initial image.
    Then I will take four tiles, merge them to one image, scale it down by half, and save it.

    I will need to repeat that until I get to a single tile.

    It would be good to figure out how many levels of zoom there are, because in DZI the smallest layer is 0 or 1, and the largest is the original image.

    */

    let mut layer_cols = dzi_dimensions.cols;
    let mut layer_rows = dzi_dimensions.rows;

    // If 0, it's all layers. Else, do the target layer only
    if layer_to_prepare == 0 {
        for i in 0..dzi_dimensions.zoom_levels {
            let next_layer = dzi_dimensions.zoom_levels - i - 1;

            // just do one layer for testing
            println!("Preparing scaled layer {}...", next_layer);
            let start_time = Instant::now();
            prepare_scaled_layer(
                next_layer,
                &output_file_stem,
                tile_size,
                &output_folder,
                layer_cols,
                layer_rows,
                should_use_bilinear_filtering,
            );
            let end_time = Instant::now();
            println!(
                "Layer {} prepared in {:?}",
                next_layer,
                end_time.duration_since(start_time)
            );

            // Update the layer dimensions for the next layer
            layer_cols = dzi_dimensions.cols.div_ceil(2_u32.pow(i + 1));
            layer_rows = dzi_dimensions.rows.div_ceil(2_u32.pow(i + 1));
        }

        if should_generate_metadata_file {
            let metadata_content = prepare_metadata_content(
                tile_size,
                0,
                0,
                dzi_dimensions.zoom_levels,
                width,
                height,
            );

            write_metadata_file(metadata_content, &output_folder);
        }
    }
}

/// ## calculate_zoom_levels
/// Calculates the number of zoom levels for a given tile_size and image size.
///
/// If the tile size is x, this is how many zoom layers can fit in the max dimensions
fn calculate_zoom_levels(height: u32, width: u32, tile_size: u32) -> u32 {
    let mut h = height;
    let mut w = width;

    // Do we need this? Does it produce the 0th layer anyway?
    // if tile_size >= height && tile_size >= width {
    //     return 1;
    // }

    let mut zoom_levels = 0;

    while h > tile_size || w > tile_size {
        h /= 2;
        w /= 2;
        zoom_levels += 1;
    }
    return zoom_levels;
}

fn copy_pixels_to_tile(image: &Image<Rgba>, tile_size: u32, x: u32, y: u32) -> Image<Rgba> {
    let mut tile = Image::new(
        tile_size,
        tile_size,
        Rgba {
            r: 0,
            g: 0,
            b: 0,
            a: 0,
        },
    );
    for i in 0..tile_size {
        for j in 0..tile_size {
            let mut new_pixel = Rgba {
                r: 0,
                g: 0,
                b: 0,
                a: 0,
            };
            let source_pixel = image.get_pixel(x + i, y + j).unwrap_or(&Rgba {
                r: 0,
                g: 0,
                b: 0,
                a: 0,
            });

            new_pixel.r = source_pixel.r;
            new_pixel.g = source_pixel.g;
            new_pixel.b = source_pixel.b;
            new_pixel.a = source_pixel.a;

            tile.set_pixel(i, j, new_pixel);
        }
    }
    return tile;
}

fn get_file_name(x: u32, y: u32, z: u32, prefix: &str) -> String {
    if prefix.is_empty() {
        return format!("{}_{}_{}", z, y, x);
    }
    return format!("{}_{}_{}_{}", prefix, z, y, x);
}

fn prepare_first_layer(
    image: &Image<Rgba>,
    tile_size: u32,
    dzi_dimensions: &DZIDimensions,
    output_folder: &str,
    prefix: &str,
) -> () {
    for y in 0..dzi_dimensions.rows {
        for x in 0..dzi_dimensions.cols {
            let tile = copy_pixels_to_tile(image, tile_size, x * tile_size, y * tile_size);
            let file_name = get_file_name(x, y, dzi_dimensions.zoom_levels, prefix);
            let output_file = format!("{}/{}.png", output_folder, file_name);
            tile.save(ril::ImageFormat::Png, output_file)
                .expect("Error saving image");
        }
    }
}

// Loads an image, or creates a blank, black image
fn get_image_or_blank(
    level: u32,
    x: u32,
    y: u32,
    prefix: &str,
    tile_size: u32,
    output_folder: &str,
) -> Image<Rgba> {
    let image_name = get_file_name(x, y, level, prefix);
    let image_path = format!("{}/{}.png", output_folder, image_name);
    let result: Image<Rgba> =
        Image::open(image_path).unwrap_or(Image::new(tile_size, tile_size, Rgba::black()));
    return result;
}

// Loads four tiles, pastes them onto a new image, and returns it
fn prepare_scaled_tile(
    level: u32,
    x: u32,
    y: u32,
    prefix: &str,
    tile_size: u32,
    output_folder: &str,
    should_use_bilinear_filtering: bool,
) -> Image<Rgba> {
    let top_left = get_image_or_blank(level, x, y, prefix, tile_size, output_folder);
    let top_right = get_image_or_blank(level, x + 1, y, prefix, tile_size, output_folder);
    let bottom_left = get_image_or_blank(level, x, y + 1, prefix, tile_size, output_folder);
    let bottom_right = get_image_or_blank(level, x + 1, y + 1, prefix, tile_size, output_folder);

    let mut new_image = Image::new(tile_size * 2, tile_size * 2, Rgba::black());
    new_image.paste(0, 0, &top_left);
    new_image.paste(tile_size, 0, &top_right);
    new_image.paste(0, tile_size, &bottom_left);
    new_image.paste(tile_size, tile_size, &bottom_right);

    let resize_algorithm = if should_use_bilinear_filtering {
        ril::ResizeAlgorithm::Bilinear
    } else {
        ril::ResizeAlgorithm::Nearest
    };

    new_image.resize(tile_size, tile_size, resize_algorithm);
    return new_image;
}

fn prepare_scaled_layer(
    level: u32,
    prefix: &str,
    tile_size: u32,
    output_folder: &str,
    layer_cols: u32,
    layer_rows: u32,
    should_use_bilinear_filtering: bool,
) {
    for y in (0..layer_rows).step_by(2) {
        for x in (0..layer_cols).step_by(2) {
            let tile = prepare_scaled_tile(
                level + 1,
                x,
                y,
                prefix,
                tile_size,
                output_folder,
                should_use_bilinear_filtering,
            );
            let file_name = get_file_name(x / 2, y / 2, level, prefix);
            let output_file = format!("{}/{}.png", output_folder, file_name);
            tile.save(ril::ImageFormat::Png, output_file)
                .expect("Error saving image");
        }
    }
}

/// ## prepare_metadata_content
/// Takes the required metadata file parameters and returns the XML file content as a string.
fn prepare_metadata_content(
    tile_size: u32,
    overlap: u32,
    min_level: u32,
    max_level: u32,
    width: u32,
    height: u32,
) -> String {
    return format!("<Image TileSize=\"{}\" Overlap=\"{}\" Format=\"png\" MinLevel=\"{}\" MaxLevel=\"{}\" xmlns=\"http://schemas.microsoft.com/deepzoom/2008\"><Size Width=\"{}\" Height=\"{}\" /></Image>", tile_size, overlap, min_level, max_level, width, height);
}

/// ## write_metadata_file
/// Creates the metadata file, and writes the content to it.
fn write_metadata_file(metadata_content: String, output_folder: &str) {
    let metadata_file = format!("{}/metadata.xml", output_folder);
    let mut file = File::create(metadata_file).expect("Error creating metadata file");
    file.write_all(metadata_content.as_bytes())
        .expect("Error writing metadata to file");
}

#[cfg(test)]
mod tests;

/*
Example metadata file:
<Image TileSize="256" Overlap="0" Format="png" MinLevel="0" MaxLevel="7" xmlns="http://schemas.microsoft.com/deepzoom/2008"><Size Width="23039" Height="13325" /></Image>
*/

/*
To prepare the next layer, I need to:
take the width and height of the previous layer
divide the width and half in two, and use this as the loop values
attempt to load x1, x2, y1, and y2 tiles - if a tile doesn't load, a blank tile should be used
create a new image that is the w2 and h2,
paste the x1, x2, y1, and y2 tiles onto the new image
scale the new image down by half
save it using the next layer's number

this is then repeated until the layer is 1x1

*/
