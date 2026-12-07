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
