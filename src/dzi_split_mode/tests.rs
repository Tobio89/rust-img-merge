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
