#[cfg(test)]
use super::*;

mod calculate_zoom_levels {
    use std::assert_eq;

    use super::*;

    #[test]
    fn gets_correct_number_of_zoom_levels_for_given_args() {
        assert_eq!(calculate_zoom_levels(10000, 10000, 200), 6);
        assert_eq!(calculate_zoom_levels(20000, 20000, 200), 7);
        assert_eq!(calculate_zoom_levels(10000, 10000, 100), 7);
        assert_eq!(calculate_zoom_levels(1000, 1000, 200), 3);
    }
    #[test]
    // Tests for when height/width doesn't divide with tile_size cleanly
    fn gets_correct_number_of_zoom_levels_when_tile_size_not_a_factor() {
        assert_eq!(calculate_zoom_levels(7000, 7000, 256), 5);
    }

    #[test]
    fn handles_tile_size_greater_than_dimensions() {
        // should be 1
        assert_eq!(calculate_zoom_levels(1000, 1000, 1000), 0);
        assert_eq!(calculate_zoom_levels(100, 100, 2000), 0);
    }

    #[test]
    fn handles_non_square_dimensions() {
        // should be 1
        assert_eq!(calculate_zoom_levels(10000, 6000, 1000), 4);
        assert_eq!(calculate_zoom_levels(6000, 10000, 1000), 4);
        assert_eq!(calculate_zoom_levels(6000, 10000, 128), 7);
    }
}

mod get_file_name {
    use super::*;

    #[test]
    fn prepares_file_name_without_prefix() {
        assert_eq!(get_file_name(4, 4, 4, ""), "4_4_4");
        assert_eq!(get_file_name(1, 2, 3, ""), "3_2_1");
    }

    #[test]
    fn prepares_file_name_with_prefix() {
        assert_eq!(get_file_name(4, 4, 4, "mars"), "mars_4_4_4");
        assert_eq!(get_file_name(1, 2, 3, "mars"), "mars_3_2_1");
    }
}

mod prepare_metadata_content {
    use super::*;

    #[test]
    fn prepares_correct_metadata_content() {
        let expected_1 = "<Image TileSize=\"256\" Overlap=\"0\" Format=\"png\" MinLevel=\"0\" MaxLevel=\"12\" xmlns=\"http://schemas.microsoft.com/deepzoom/2008\"><Size Width=\"102400\" Height=\"102400\" /></Image>";
        let expected_2 = "<Image TileSize=\"256\" Overlap=\"128\" Format=\"png\" MinLevel=\"3\" MaxLevel=\"12\" xmlns=\"http://schemas.microsoft.com/deepzoom/2008\"><Size Width=\"102400\" Height=\"102400\" /></Image>";
        assert_eq!(
            prepare_metadata_content(256, 0, 0, 12, 102400, 102400),
            expected_1
        );

        assert_eq!(
            prepare_metadata_content(256, 128, 3, 12, 102400, 102400),
            expected_2
        );
    }
}

mod get_image_or_blank {
    use super::*;

    #[test]
    fn gets_existing_image_tile_data() {
        let result_1 = get_image_or_blank(6, 10, 17, "mars", 256, "./test_files");
        let pixel_1 = result_1.get_pixel(128, 128).unwrap();
        assert!(
            pixel_1.r != 0 || pixel_1.g != 0 || pixel_1.b != 0,
            "Expected a real image, got a black fallback"
        );

        let result_2 = get_image_or_blank(6, 13, 8, "annotated", 256, "./test_files");
        let pixel_2 = result_2.get_pixel(128, 128).unwrap();
        assert!(
            pixel_2.r != 0 || pixel_2.g != 0 || pixel_2.b != 0,
            "Expected a real image, got a black fallback"
        );
    }

    #[test]
    fn gets_black_tile_if_file_does_not_exist() {
        let result_1 = get_image_or_blank(6, 10, 17, "annotated", 256, "./test_files");
        let pixel_1 = result_1.get_pixel(128, 128).unwrap();
        assert!(
            pixel_1.r == 0 && pixel_1.g == 0 && pixel_1.b == 0,
            "Expected a black image, got a real image"
        );
    }
}

mod prepare_scaled_tile {
    use std::vec;

    use super::*;

    struct PixelPair(u32, u32);

    #[test]
    fn correctly_scales_four_tiles_into_one() {
        let expected = get_image_or_blank(1, 0, 0, "mars-d4-annotated-rg", 256, "./test_files");
        let result =
            prepare_scaled_tile(1, 0, 0, "mars-d4-annotated-rg", 256, "./test_files", false);

        let test_pixels: Vec<PixelPair> = vec![
            PixelPair(12, 12),
            PixelPair(100, 100),
            PixelPair(54, 54),
            PixelPair(111, 211),
            PixelPair(99, 3),
            PixelPair(46, 77),
            PixelPair(69, 51),
            PixelPair(36, 98),
        ];

        for pair in test_pixels.iter() {
            let expected_pixel = expected.get_pixel(pair.0, pair.1).unwrap();
            let result_pixel = result.get_pixel(pair.0, pair.1).unwrap();

            assert!(
                expected_pixel.r == result_pixel.r
                    || expected_pixel.g == result_pixel.g
                    || expected_pixel.b == result_pixel.b,
                "Expected pixels to match but they didn't"
            );
        }
    }
    #[test]

    fn missing_tiles_replaced_with_black() {
        let expected = get_image_or_blank(4, 0, 5, "mars-d4-annotated-rg", 256, "./test_files");
        let result =
            prepare_scaled_tile(4, 0, 5, "mars-d4-annotated-rg", 256, "./test_files", false);

        let test_pixels: Vec<PixelPair> = vec![
            PixelPair(12, 12),
            PixelPair(100, 100),
            PixelPair(54, 54),
            PixelPair(111, 211),
            PixelPair(99, 3),
            PixelPair(46, 77),
            PixelPair(69, 51),
            PixelPair(36, 98),
        ];

        for pair in test_pixels.iter() {
            let expected_pixel = expected.get_pixel(pair.0, pair.1).unwrap();
            let result_pixel = result.get_pixel(pair.0, pair.1).unwrap();

            assert!(
                expected_pixel.r == result_pixel.r
                    || expected_pixel.g == result_pixel.g
                    || expected_pixel.b == result_pixel.b,
                "Expected pixels to match but they didn't"
            );
        }

        let test_black_pixels: Vec<PixelPair> = vec![
            PixelPair(200, 200),
            PixelPair(230, 200),
            PixelPair(244, 244),
            PixelPair(211, 211),
        ];

        for pair in test_black_pixels.iter() {
            let result_pixel = result.get_pixel(pair.0, pair.1).unwrap();

            assert!(
                result_pixel.r == 0 && result_pixel.g == 0 && result_pixel.b == 0,
                "Expected a black pixel, got a real image"
            );
        }
    }
}
