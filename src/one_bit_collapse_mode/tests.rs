#[cfg(test)]
use super::*;

mod get_bit_value {
    use std::assert_eq;

    use super::*;

    #[test]
    fn gets_value_correctly() {
        assert_eq!(get_bit_value(0), 1);
        assert_eq!(get_bit_value(1), 2);
        assert_eq!(get_bit_value(2), 4);
        assert_eq!(get_bit_value(3), 8);
        assert_eq!(get_bit_value(4), 16);
        assert_eq!(get_bit_value(5), 32);
        assert_eq!(get_bit_value(6), 64);
        assert_eq!(get_bit_value(7), 128);
    }

    #[test]
    fn values_8_and_over_return_0() {
        assert_eq!(get_bit_value(8), 0);
        assert_eq!(get_bit_value(12), 0);
        assert_eq!(get_bit_value(64), 0);
        assert_eq!(get_bit_value(128), 0);
    }
}

mod write_val_to_pixel_channel {
    use crate::one_bit_collapse_mode::{write_val_to_pixel_channel, OneBitDestinationChannel};

    #[test]
    fn only_specified_channel_is_set() {
        let result_1 = write_val_to_pixel_channel(2, OneBitDestinationChannel::Red);
        let result_2 = write_val_to_pixel_channel(18, OneBitDestinationChannel::Green);
        let result_3 = write_val_to_pixel_channel(244, OneBitDestinationChannel::Blue);

        assert!(
            result_1.r == 2 && result_1.g == 0 && result_1.b == 0,
            "Expected red to be set, and green and blue to be black"
        );

        assert!(
            result_2.r == 0 && result_2.g == 18 && result_2.b == 0,
            "Expected green to be set, and red and blue to be black"
        );

        assert!(
            result_3.r == 0 && result_3.g == 0 && result_3.b == 244,
            "Expected blue to be set, and red and green to be black"
        );

        assert!(
            result_1.a == 255 && result_2.a == 255 && result_3.a == 255,
            "Expected alpha to be 255"
        );
    }
}
