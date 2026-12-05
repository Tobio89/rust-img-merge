use clap::{builder::PossibleValue, ValueEnum};
use core::f32;
use ril::Image;
use std::path::Path;

use crate::app;

pub struct SourceArgs {
    red: String,
    green: String,
    blue: String,
}

pub struct Images {
    red: Image<ril::Rgba>,
    green: Image<ril::Rgba>,
    blue: Image<ril::Rgba>,
}

pub enum CollapseColor {
    Red,
    Green,
    Blue,
}

#[derive(Clone, PartialEq)]
pub enum CollapseMode {
    Bitmask,
    Heatmap,
    PassThrough,
    Skip,
}

impl ValueEnum for CollapseMode {
    fn value_variants<'a>() -> &'a [Self] {
        &[
            CollapseMode::Bitmask,
            CollapseMode::Heatmap,
            CollapseMode::PassThrough,
            CollapseMode::Skip,
        ]
    }
    fn to_possible_value(&self) -> Option<PossibleValue> {
        match self {
            CollapseMode::Bitmask => Some(PossibleValue::new("bitmask")),
            CollapseMode::Heatmap => Some(PossibleValue::new("heatmap")),
            CollapseMode::PassThrough => Some(PossibleValue::new("pass-through")),
            CollapseMode::Skip => Some(PossibleValue::new("skip")),
        }
    }
}

pub struct CollapseConfig {
    red: CollapseMode,
    green: CollapseMode,
    blue: CollapseMode,
}

pub struct BBox {
    min_x: u32,
    min_y: u32,
    max_x: u32,
    max_y: u32,
}

pub struct ImageBBoxes {
    red: BBox,
    green: BBox,
    blue: BBox,
}
pub struct ImageDownscalePosition {
    full_size: ImgSize,
    full_bbox: BBox,
    scaled_size: ImgSize,
    scaled_offset: ImgSize,
    scale: ImgScale,
}
pub struct ImageOffsets {
    red: ImageDownscalePosition,
    green: ImageDownscalePosition,
    blue: ImageDownscalePosition,
}

pub struct PreparedImagePosition {
    target_size: ImgSize,
    target_offset: ImgSize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImgSize(u32, u32);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImgScale(f32, f32);

pub fn do_bitmask_mode(cli: app::BitmaskModeArgs) {
    let dry_run = cli.dry_run;

    if dry_run {
        println!("Dry run enabled! No files will be saved.");
    }

    /* About test images:
       red: cutoffs, contains three sub-colors
       green: tissue segmentation, contains one sub-color. It is a bit bigger than the others. It is not used in the app.
       blue: heatmap, contains 0-101 values for jet heatmap data.
    */

    let config = CollapseConfig {
        red: cli.red_mode,
        green: cli.green_mode,
        blue: cli.blue_mode,
    };

    if config.red != CollapseMode::Skip {
        let red_file_exists = Path::new(&cli.red_channel_file_path).exists();
        if !red_file_exists {
            panic!("Red channel file does not exist.");
        }
    }

    if config.green != CollapseMode::Skip {
        let green_file_exists = Path::new(&cli.green_channel_file_path).exists();
        if !green_file_exists {
            panic!("Green channel file does not exist.");
        }
    }

    if config.blue != CollapseMode::Skip {
        let blue_file_exists = Path::new(&cli.blue_channel_file_path).exists();
        if !blue_file_exists {
            panic!("Blue channel file does not exist.");
        }
    }

    // Prepare image locations
    let args = SourceArgs {
        red: cli.red_channel_file_path,
        green: cli.green_channel_file_path,
        blue: cli.blue_channel_file_path,
    };

    let image_bbox_config = ImageBBoxes {
        red: validate_bbox(cli.red_bbox).expect("Invalid red bbox"),
        green: validate_bbox(cli.green_bbox).expect("Invalid green bbox"),
        blue: validate_bbox(cli.blue_bbox).expect("Invalid blue bbox"),
    };

    // Make sure that the CLI source dimensions are a vector of 2.
    let original = validate_original_size(cli.source_dim).expect("Invalid source dimensions");

    println!("Loading images...");
    // Load images
    let loaded_images = Images {
        red: Image::open(args.red).expect("Error loading image: "),
        green: Image::open(args.green).expect("Error loading image: "),
        blue: Image::open(args.blue).expect("Error loading image: "),
    };

    let image_offsets = ImageOffsets {
        red: calculate_img_offset(
            loaded_images.red.height(),
            loaded_images.red.width(),
            image_bbox_config.red,
        ),
        green: calculate_img_offset(
            loaded_images.green.height(),
            loaded_images.green.width(),
            image_bbox_config.green,
        ),
        blue: calculate_img_offset(
            loaded_images.blue.height(),
            loaded_images.blue.width(),
            image_bbox_config.blue,
        ),
    };

    // The image that is the largest / the image that has been downscaled the least
    let minimum_downscale =
        get_minimum_downscale(&image_offsets).expect("Could not get minimum downscale");

    println!("Minimum downscale: {:?}", minimum_downscale);

    // The size of the source image if it were downscaled to the minimum downscale
    let downscaled_original_size = get_downscaled_size_of_original(original, minimum_downscale);

    println!("Downscaled original size: {:?}", downscaled_original_size);

    // Whether or not the images are already at the same scale
    let is_red_same_scale = image_offsets.red.scale == minimum_downscale;
    let is_green_same_scale = image_offsets.green.scale == minimum_downscale;
    let is_blue_same_scale = image_offsets.blue.scale == minimum_downscale;

    // The target size for each image - either its existing size, or a new size according to the minimum downscale
    let red_channel_target_size = {
        if is_red_same_scale {
            PreparedImagePosition {
                target_size: image_offsets.red.scaled_size,
                target_offset: image_offsets.red.scaled_offset,
            }
        } else {
            calculate_target_size_for_scaled_image(image_offsets.red, minimum_downscale)
        }
    };

    let green_channel_target_size = {
        if is_green_same_scale {
            PreparedImagePosition {
                target_size: image_offsets.green.scaled_size,
                target_offset: image_offsets.green.scaled_offset,
            }
        } else {
            calculate_target_size_for_scaled_image(image_offsets.green, minimum_downscale)
        }
    };

    let blue_channel_target_size = {
        if is_blue_same_scale {
            PreparedImagePosition {
                target_size: image_offsets.blue.scaled_size,
                target_offset: image_offsets.blue.scaled_offset,
            }
        } else {
            calculate_target_size_for_scaled_image(image_offsets.blue, minimum_downscale)
        }
    };

    if dry_run {
        println!("Dry run complete.");
        return;
    }

    // Create blank image to paste onto
    let blank_image = Image::new(
        downscaled_original_size.0,
        downscaled_original_size.1,
        ril::Rgba {
            r: 0,
            g: 0,
            b: 0,
            a: 0,
        },
    );

    // Copy blank image for each channel
    let mut destination_channels = Images {
        red: blank_image.clone(),
        green: blank_image.clone(),
        blue: blank_image.clone(),
    };

    // Either creates a resized copy of the image, or just clones it if it's already the right size
    let resized_images = Images {
        red: {
            if !is_red_same_scale {
                loaded_images.red.resized(
                    red_channel_target_size.target_size.0,
                    red_channel_target_size.target_size.1,
                    ril::ResizeAlgorithm::Nearest,
                )
            } else {
                loaded_images.red.clone()
            }
        },
        green: {
            if !is_green_same_scale {
                loaded_images.green.resized(
                    green_channel_target_size.target_size.0,
                    green_channel_target_size.target_size.1,
                    ril::ResizeAlgorithm::Nearest,
                )
            } else {
                loaded_images.green.clone()
            }
        },
        blue: {
            if !is_blue_same_scale {
                loaded_images.blue.resized(
                    blue_channel_target_size.target_size.0,
                    blue_channel_target_size.target_size.1,
                    ril::ResizeAlgorithm::Nearest,
                )
            } else {
                loaded_images.blue.clone()
            }
        },
    };

    // Paste images onto blank images to fit
    destination_channels.red.paste(
        red_channel_target_size.target_offset.0,
        red_channel_target_size.target_offset.1,
        &resized_images.red,
    );

    destination_channels.green.paste(
        green_channel_target_size.target_offset.0,
        green_channel_target_size.target_offset.1,
        &resized_images.green,
    );

    destination_channels.blue.paste(
        blue_channel_target_size.target_offset.0,
        blue_channel_target_size.target_offset.1,
        &resized_images.blue,
    );
    println!("Images fitted.");

    println!("Processing images...");
    // Collapse grayscale image to single channels
    let collapsed_images = Images {
        red: destination_channels
            .red
            .map_pixels(|pixel| collapse_grey_to_color(pixel, CollapseColor::Red, &config)),
        green: destination_channels
            .green
            .map_pixels(|pixel| collapse_grey_to_color(pixel, CollapseColor::Green, &config)),
        blue: destination_channels
            .blue
            .map_pixels(|pixel| collapse_grey_to_color(pixel, CollapseColor::Blue, &config)),
    };
    println!("Images processed.");

    println!("Creating destination image...");

    // Initialize destination image
    let mut combined_image = blank_image;

    println!("Combining pixel data...");
    // Map over destination image and combine red and blue channels
    combined_image = combined_image.map_pixels_with_coords(|x, y, _p| {
        let red_px = collapsed_images.red.get_pixel(x, y).unwrap_or(&ril::Rgba {
            r: 0,
            g: 0,
            b: 0,
            a: 255,
        });
        let blue_px = collapsed_images.blue.get_pixel(x, y).unwrap_or(&ril::Rgba {
            r: 0,
            g: 0,
            b: 0,
            a: 255,
        });
        let green_px = collapsed_images
            .green
            .get_pixel(x, y)
            .unwrap_or(&ril::Rgba {
                r: 0,
                g: 0,
                b: 0,
                a: 255,
            });
        let new_px = ril::Rgba {
            r: red_px.r,
            g: green_px.g,
            b: blue_px.b,
            a: 255,
        };
        return new_px;
    });
    println!("Pixel data combined.");

    println!("Saving image...");
    // Save dat shit
    combined_image
        .save(ril::ImageFormat::Png, cli.output_file)
        .expect("could not save image");
    println!("....and done!");
}

/// # Get minimum downscale
/// Given a struct of ImageOffsets (image sizing information), return the value of the smallest downscale.
///
/// This function is used to figure out which image has been down-scaled the least, which is used as the basis for resizing other images.
fn get_minimum_downscale(offsets: &ImageOffsets) -> Result<ImgScale, std::io::Error> {
    let x_scales = vec![
        offsets.red.scale.0,
        offsets.green.scale.0,
        offsets.blue.scale.0,
    ];

    let y_scales = vec![
        offsets.red.scale.1,
        offsets.green.scale.1,
        offsets.blue.scale.1,
    ];

    let min_x_offset = x_scales.iter().fold(f32::INFINITY, |a, &b| a.min(b));
    let min_y_offset = y_scales.iter().fold(f32::INFINITY, |a, &b| a.min(b));

    return Ok(ImgScale(min_x_offset, min_y_offset));
}

/// # Get downscaled size of original
/// Given the size of the original image, and a chosen downscale, return the size of the image after downscaling.
///
/// This function is used to calculate the size of the output when downscaled to match the other images.
fn get_downscaled_size_of_original(original: ImgSize, downscale: ImgScale) -> ImgSize {
    let new_width = ((original.0 as f32) / downscale.0) as u32;
    let new_height = ((original.1 as f32) / downscale.1) as u32;

    return ImgSize(new_width, new_height);
}

/// # bit-ize
/// Given an 8-bit number, return the nearest power of 2.
///
/// This function is used to convert an indexed colour to a bitmasked colour.
///
/// If a pixel value is 3 (the third indexed colour), it will return 4, the bitmasked value for that colour.
///
/// / Bitmasked values can be combined to create a new number that can be deconstructed back into the original colours.
fn bit_ize(n: u8) -> u8 {
    if n == 0 {
        return 0;
    };
    if n == 1 {
        return 1;
    }
    if n == 2 {
        return 2;
    }
    return (2 as u8).pow((n - 1) as u32);
}

/// # Collapse grey to color
/// Given a ril::Rgba pixel, a CollapseColor, and a CollapseConfig, return a new ril::Rgba pixel
///
/// This function is used to collapse a grey (rgb) pixel value into a single channel.
///
/// For example, a pixel of (5, 5, 5) can be collapsed into the red channel (5, 0, 0)
///
/// By passing in CollapseConfig, it is possible to choose to bitmask the value or use it as a heatmap.
fn collapse_grey_to_color(
    pixel: ril::Rgba,
    color: CollapseColor,
    config: &CollapseConfig,
) -> ril::Rgba {
    let mut result = ril::Rgba {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };

    match color {
        CollapseColor::Red => {
            result.r = convert_color_value(pixel.r, &config.red);
        }
        CollapseColor::Green => {
            result.g = convert_color_value(pixel.g, &config.green);
        }
        CollapseColor::Blue => {
            result.b = convert_color_value(pixel.b, &config.blue);
        }
    }

    // remove mutability
    let result = result;
    return result;
}

/// # Bit-ize or jet-ize
/// Given an 8-bit number and a CollapseMode, return a new 8-bit number.
///
/// This function is used to convert an indexed colour to a bitmasked colour.
///
/// It can also pass the value through unchanged, in case of heatmap, or pass through.
///
/// It can also skip the value entirely by returning 0.
fn convert_color_value(value: u8, mode: &CollapseMode) -> u8 {
    match mode {
        CollapseMode::Bitmask => {
            return bit_ize(value);
        }
        CollapseMode::Heatmap => {
            return value;
        }
        CollapseMode::PassThrough => {
            return value;
        }
        CollapseMode::Skip => {
            return 0;
        }
    }
}
/// # Validate BBox
/// Given a Vec<u32>, return a BBox.
///
/// This function is used to check that the bbox options passed into the CLI are valid.
fn validate_bbox(bbox: Vec<u32>) -> Result<BBox, std::io::Error> {
    if bbox.len() != 4 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "bbox must have 4 values",
        ));
    }

    let min_x = bbox[0];
    let min_y = bbox[1];
    let max_x = bbox[2];
    let max_y = bbox[3];

    return Ok(BBox {
        min_x,
        min_y,
        max_x,
        max_y,
    });
}

/// # Validate Original Size
/// Given a Vec<u32>, return ImgSize.
///
/// This function is used to check that the original image size option passed into the CLI is valid.
fn validate_original_size(size: Vec<u32>) -> Result<ImgSize, std::io::Error> {
    if size.len() != 2 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "size must have 2 values",
        ));
    }

    let width = size[0];
    let height = size[1];

    return Ok(ImgSize(width, height));
}

/// # Calculate Img Offset
/// Given an image height, image width, and a BBox, return an ImageDownscalePosition.
///
/// This function produces an ImageDownscalePosition, which contains information about the image's size, offset, and scale, in both full and scaled versions.
fn calculate_img_offset(img_height: u32, img_width: u32, img_bbox: BBox) -> ImageDownscalePosition {
    let true_width = img_bbox.max_x - img_bbox.min_x;
    let true_height = img_bbox.max_y - img_bbox.min_y;

    let downscale_x: f32 = (true_width as f32 / img_width as f32) as f32;
    let downscale_y: f32 = (true_height as f32 / img_height as f32) as f32;

    let scaled_bbox_x = ((img_bbox.min_x as f32) / downscale_x).round() as u32;
    let scaled_bbox_y = ((img_bbox.min_y as f32) / downscale_y).round() as u32;

    return ImageDownscalePosition {
        full_size: ImgSize(true_width, true_height),
        full_bbox: img_bbox,
        scaled_size: ImgSize(img_width, img_height),
        scaled_offset: ImgSize(scaled_bbox_x, scaled_bbox_y),
        scale: ImgScale(downscale_x, downscale_y),
    };
}

/// # Calculate Target Size for Scaled Image
/// Given an ImageDownscalePosition and an ImgScale, return a PreparedImagePosition.
///
/// This function takes the data for a downscaled image, and a target scale, and returns the target size and offset for the image to be resized to.
///
/// This is because when resizing with RIL, you need to provide a target size, not a scale value.
fn calculate_target_size_for_scaled_image(
    image: ImageDownscalePosition,
    target_scale: ImgScale,
) -> PreparedImagePosition {
    let target_width = (image.full_size.0 as f32) / target_scale.0;
    let target_height = (image.full_size.1 as f32) / target_scale.1;

    return PreparedImagePosition {
        target_size: ImgSize(target_width.round() as u32, target_height.round() as u32),
        target_offset: ImgSize(
            ((image.full_bbox.min_x as f32) / target_scale.0).round() as u32,
            ((image.full_bbox.min_y as f32) / target_scale.1).round() as u32,
        ),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    mod get_minimum_downscale {
        use super::*;

        #[test]
        fn gets_minimum_downscale_from_three_different_values() {
            let test_offsets = ImageOffsets {
                red: ImageDownscalePosition {
                    full_size: ImgSize(1000, 1000),
                    full_bbox: BBox {
                        min_x: 20,
                        min_y: 20,
                        max_x: 880,
                        max_y: 880,
                    },
                    scaled_size: ImgSize(1000, 1000),
                    scaled_offset: ImgSize(1000, 1000),
                    scale: ImgScale(5.0, 5.0),
                },
                green: ImageDownscalePosition {
                    full_size: ImgSize(1000, 1000),
                    full_bbox: BBox {
                        min_x: 20,
                        min_y: 20,
                        max_x: 880,
                        max_y: 880,
                    },
                    scaled_size: ImgSize(1000, 1000),
                    scaled_offset: ImgSize(1000, 1000),
                    scale: ImgScale(2.5, 2.5),
                },
                blue: ImageDownscalePosition {
                    full_size: ImgSize(1000, 1000),
                    full_bbox: BBox {
                        min_x: 20,
                        min_y: 20,
                        max_x: 880,
                        max_y: 880,
                    },
                    scaled_size: ImgSize(1000, 1000),
                    scaled_offset: ImgSize(1000, 1000),
                    scale: ImgScale(1.2, 1.2),
                },
            };

            let expected = ImgScale(1.2, 1.2);
            let result = get_minimum_downscale(&test_offsets).unwrap();
            assert_eq!(result.0, expected.0);
            assert_eq!(result.1, expected.1);
        }

        #[test]
        fn gets_minimum_downscale_when_all_scale_values_are_same() {
            let test_offsets = ImageOffsets {
                red: ImageDownscalePosition {
                    full_size: ImgSize(1000, 1000),
                    full_bbox: BBox {
                        min_x: 20,
                        min_y: 20,
                        max_x: 880,
                        max_y: 880,
                    },
                    scaled_size: ImgSize(1000, 1000),
                    scaled_offset: ImgSize(1000, 1000),
                    scale: ImgScale(1.2, 1.2),
                },
                green: ImageDownscalePosition {
                    full_size: ImgSize(1000, 1000),
                    full_bbox: BBox {
                        min_x: 20,
                        min_y: 20,
                        max_x: 880,
                        max_y: 880,
                    },
                    scaled_size: ImgSize(1000, 1000),
                    scaled_offset: ImgSize(1000, 1000),
                    scale: ImgScale(1.2, 1.2),
                },
                blue: ImageDownscalePosition {
                    full_size: ImgSize(1000, 1000),
                    full_bbox: BBox {
                        min_x: 20,
                        min_y: 20,
                        max_x: 880,
                        max_y: 880,
                    },
                    scaled_size: ImgSize(1000, 1000),
                    scaled_offset: ImgSize(1000, 1000),
                    scale: ImgScale(1.2, 1.2),
                },
            };

            let expected = ImgScale(1.2, 1.2);
            let result = get_minimum_downscale(&test_offsets).unwrap();
            assert_eq!(result.0, expected.0);
            assert_eq!(result.1, expected.1);
        }
    }

    mod get_downscaled_size_of_original {
        use super::*;

        #[test]
        fn down_scales_image_size_by_given_scale() {
            let original_scale_value = ImgSize(2000, 2000);
            let scale_amount = ImgScale(2.0, 2.0);

            let expected = ImgSize(1000, 1000);
            let result = get_downscaled_size_of_original(original_scale_value, scale_amount);
            assert_eq!(result.0, expected.0);
            assert_eq!(result.1, expected.1);
        }

        #[test]
        fn returns_floor_value_if_scale_value_is_not_a_factor() {
            let original_scale_value = ImgSize(3000, 3000);
            let scale_amount = ImgScale(7.0, 7.0);

            let expected = ImgSize(428, 428);
            let result = get_downscaled_size_of_original(original_scale_value, scale_amount);
            assert_eq!(result.0, expected.0);
            assert_eq!(result.1, expected.1);
        }

        #[test]
        fn scales_width_and_height_independently() {
            let original_scale_value = ImgSize(3000, 3000);
            let scale_amount = ImgScale(7.0, 2.0);

            let expected = ImgSize(428, 1500);
            let result = get_downscaled_size_of_original(original_scale_value, scale_amount);
            assert_eq!(result.0, expected.0);
            assert_eq!(result.1, expected.1);
        }

        #[test]
        fn scales_with_a_float_scale_value() {
            let original_scale_value = ImgSize(5000, 5000);
            let scale_amount = ImgScale(2.5, 2.5);

            let expected = ImgSize(2000, 2000);
            let result = get_downscaled_size_of_original(original_scale_value, scale_amount);
            assert_eq!(result.0, expected.0);
            assert_eq!(result.1, expected.1);
        }
    }

    mod bit_ize {
        use std::assert_eq;

        use super::*;

        #[test]
        fn returns_0_if_input_is_0() {
            assert_eq!(bit_ize(0), 0);
        }

        #[test]
        fn returns_1_if_input_is_1() {
            assert_eq!(bit_ize(1), 1);
        }

        #[test]
        fn returns_2_if_input_is_2() {
            assert_eq!(bit_ize(2), 2);
        }

        #[test]
        fn returns_4_if_input_is_3() {
            assert_eq!(bit_ize(3), 4);
        }

        #[test]
        fn returns_128_if_input_is_8() {
            assert_eq!(bit_ize(8), 128);
        }
    }

    mod convert_color_value {
        use std::assert_eq;

        use super::*;

        #[test]
        fn returns_bit_ized_value_for_mode_bitmask() {
            assert_eq!(convert_color_value(8, &CollapseMode::Bitmask), 128);
            assert_eq!(convert_color_value(3, &CollapseMode::Bitmask), 4);
        }

        #[test]
        fn returns_0_for_mode_skip() {
            assert_eq!(convert_color_value(8, &CollapseMode::Skip), 0);
        }

        #[test]
        fn returns_given_value_as_is_for_mode_heatmap() {
            assert_eq!(convert_color_value(37, &CollapseMode::Heatmap), 37);
            assert_eq!(convert_color_value(222, &CollapseMode::Heatmap), 222);
        }

        #[test]
        fn returns_given_value_as_is_for_mode_pass_through() {
            assert_eq!(convert_color_value(37, &CollapseMode::PassThrough), 37);
            assert_eq!(convert_color_value(222, &CollapseMode::PassThrough), 222);
        }
    }

    mod collapse_grey_to_color {
        use std::assert_eq;

        use super::*;

        #[test]
        fn applies_passthrough_pixel_color_to_specified_color_channel_only() {
            let case_pixel = ril::Rgba {
                r: 200,
                g: 200,
                b: 200,
                a: 200,
            };

            let case_config = CollapseConfig {
                red: CollapseMode::PassThrough,
                blue: CollapseMode::Skip,
                green: CollapseMode::Skip,
            };

            let result = collapse_grey_to_color(case_pixel, CollapseColor::Red, &case_config);

            assert_eq!(result.r, 200);
            assert_eq!(result.g, 0);
            assert_eq!(result.b, 0);
        }

        #[test]
        fn applies_bitmask_pixel_color_to_specified_color_channel_only() {
            let case_pixel = ril::Rgba {
                r: 200,
                g: 200,
                b: 8,
                a: 200,
            };

            let case_config = CollapseConfig {
                red: CollapseMode::Skip,
                green: CollapseMode::Skip,
                blue: CollapseMode::Bitmask,
            };

            let result = collapse_grey_to_color(case_pixel, CollapseColor::Blue, &case_config);

            assert_eq!(result.r, 0);
            assert_eq!(result.g, 0);
            assert_eq!(result.b, 128);
        }

        #[test]
        fn ignores_config_for_other_color_channels_not_specified() {
            let case_pixel = ril::Rgba {
                r: 200,
                g: 200,
                b: 8,
                a: 200,
            };

            let case_config = CollapseConfig {
                red: CollapseMode::Heatmap,
                green: CollapseMode::Skip,
                blue: CollapseMode::Bitmask,
            };

            let result = collapse_grey_to_color(case_pixel, CollapseColor::Blue, &case_config);

            assert_eq!(result.r, 0);
            assert_eq!(result.g, 0);
            assert_eq!(result.b, 128);
        }
    }

    mod validate_bbox {
        use std::{assert_eq, vec};

        use super::*;

        #[test]
        fn returns_error_if_input_vec_has_less_than_4_values() {
            let result = validate_bbox(vec![200, 200, 200]);
            assert!(result.is_err());
        }

        #[test]
        fn returns_error_if_input_vec_has_more_than_4_values() {
            let result = validate_bbox(vec![200, 200, 200, 100, 5]);
            assert!(result.is_err());
        }

        #[test]
        fn returns_bbox_struct_if_input_vec_has_exactly_4_values() {
            let result = validate_bbox(vec![100, 200, 300, 400]);
            assert!(result.is_ok());
            let bbox = result.unwrap();
            assert_eq!(bbox.min_x, 100);
            assert_eq!(bbox.min_y, 200);
            assert_eq!(bbox.max_x, 300);
            assert_eq!(bbox.max_y, 400);
        }
    }

    mod validate_original_size {
        use std::{assert_eq, vec};

        use super::*;

        #[test]
        fn returns_error_if_input_vec_has_less_than_2_values() {
            let result = validate_original_size(vec![200]);
            assert!(result.is_err());
        }

        #[test]
        fn returns_error_if_input_vec_has_more_than_2_values() {
            let result = validate_original_size(vec![200, 200, 200]);
            assert!(result.is_err());
        }

        #[test]
        fn returns_imgsize_tuple_if_input_vec_has_exactly_2_values() {
            let result = validate_original_size(vec![100, 200]);
            assert!(result.is_ok());
            let size = result.unwrap();
            assert_eq!(size.0, 100);
            assert_eq!(size.1, 200);
        }
    }
}
