#[cfg(test)]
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

mod calculate_img_offset {
    use std::assert_eq;

    use super::*;
    #[test]
    fn returns_correct_true_height_and_width() {
        let result = calculate_img_offset(
            10000,
            10000,
            BBox {
                min_x: (1000),
                min_y: (1000),
                max_x: (9000),
                max_y: (9000),
            },
        );
        assert_eq!(result.full_size, ImgSize(8000, 8000));
    }

    #[test]
    fn bbox_is_returned_as_is() {
        let expected = BBox {
            min_x: (1000),
            min_y: (1000),
            max_x: (9000),
            max_y: (9000),
        };

        let result = calculate_img_offset(
            10000,
            10000,
            BBox {
                min_x: (1000),
                min_y: (1000),
                max_x: (9000),
                max_y: (9000),
            },
        );

        assert_eq!(result.full_bbox.max_x, expected.max_x);
        assert_eq!(result.full_bbox.max_y, expected.max_y);
        assert_eq!(result.full_bbox.min_x, expected.min_x);
        assert_eq!(result.full_bbox.min_y, expected.min_y);
    }

    #[test]
    fn scaled_size_property_matches_img_height_and_width_as_is() {
        let expected = ImgSize(10000, 10000);
        let result = calculate_img_offset(
            10000,
            10000,
            BBox {
                min_x: (1000),
                min_y: (1000),
                max_x: (9000),
                max_y: (9000),
            },
        );

        assert_eq!(result.scaled_size, expected);
    }

    #[test]
    fn correctly_calculates_scale_value() {
        let expected = ImgScale(0.8, 0.8);

        let result = calculate_img_offset(
            10000,
            10000,
            BBox {
                min_x: (1000),
                min_y: (1000),
                max_x: (9000),
                max_y: (9000),
            },
        );

        assert_eq!(result.scale, expected);
    }

    #[test]
    fn correctly_calculates_scale_of_offset() {
        let expected = ImgSize(1250, 1250);

        let result = calculate_img_offset(
            10000,
            10000,
            BBox {
                min_x: (1000),
                min_y: (1000),
                max_x: (9000),
                max_y: (9000),
            },
        );

        assert_eq!(result.scaled_offset, expected);
    }
}

mod calculate_target_size_for_scaled_image {
    use std::assert_eq;

    use super::*;

    #[test]
    fn scales_a_8000sq_bbox_to_16000_for_scale_of_0_point_5() {
        let case_image = calculate_img_offset(
            10000,
            10000,
            BBox {
                min_x: (1000),
                min_y: (1000),
                max_x: (9000),
                max_y: (9000),
            },
        );

        let result = calculate_target_size_for_scaled_image(case_image, ImgScale(0.5, 0.5));

        assert_eq!(result.target_size, ImgSize(16000, 16000));
    }

    #[test]
    fn scales_a_1000_offset_to_2000_for_scale_of_0_point_5() {
        let case_image = calculate_img_offset(
            10000,
            10000,
            BBox {
                min_x: (1000),
                min_y: (1000),
                max_x: (9000),
                max_y: (9000),
            },
        );

        let result = calculate_target_size_for_scaled_image(case_image, ImgScale(0.5, 0.5));

        assert_eq!(result.target_offset, ImgSize(2000, 2000));
    }
}
