use std::str::FromStr;

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Orientation {
    North,
    South,
    East,
    West,
}

#[derive(Debug, PartialEq)]
pub enum OrientationError {
    // Unknown instruction
    UnKnown,
}

impl FromStr for Orientation {
    type Err = OrientationError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "North" => Ok(Orientation::North),
            "West" => Ok(Orientation::West),
            "South" => Ok(Orientation::South),
            "East" => Ok(Orientation::East),
            _ => Err(OrientationError::UnKnown)
        }
    }
}

impl Orientation {

    // 1. rotate_left/rotate_right read more naturally as methods than as associated functions.
    // The more idiomatic shape is orientation.rotate_left() — i.e. pub fn rotate_left(self)
    // -> Orientation taking self by value instead of a free function taking orientation: Orientation as a parameter.
    //
    // That only reads cleanly if Orientation is Copy though — worth adding #[derive(Debug, PartialEq, Copy, Clone)].
    // a small, data-less enum like this is exactly the case Copy exists for — cheap to duplicate, no ownership cost to passing by value instead of by reference.
    pub fn rotate_left(self) -> Orientation {
        match self {
            Orientation::North => Orientation::West,
            Orientation::West => Orientation::South,
            Orientation::South => Orientation::East,
            Orientation::East => Orientation::North,
        }
    }

    pub fn rotate_right(self) -> Orientation {
        match self {
            Orientation::North => Orientation::East,
            Orientation::East => Orientation::South,
            Orientation::South => Orientation::West,
            Orientation::West => Orientation::North,
        }
    }
}

#[cfg(test)]
mod orientation_tests {
    use super::*;

    macro_rules! test_from_str_works_properly {
        ($name:ident, $input:expr, $expected:expr) => {
            #[test]
            fn $name() {
                assert_eq!(Orientation::from_str($input), Ok($expected));
            }
        };
    }

    test_from_str_works_properly!(from_str_works_with_north, "North", Orientation::North);
    test_from_str_works_properly!(from_str_works_with_west, "West", Orientation::West);
    test_from_str_works_properly!(from_str_works_with_south, "South", Orientation::South);
    test_from_str_works_properly!(from_str_works_with_east, "East", Orientation::East);

    #[test]
    fn from_str_returns_error_if_unknown_orientation() {
        assert_eq!(Orientation::from_str("SouthEast"), Err(OrientationError::UnKnown));
    }

    macro_rules! test_rotate_left_works_properly {
        ($name:ident, $input:expr, $expected:expr) => {
            #[test]
            fn $name() {
                assert_eq!($input.rotate_left(), $expected);
            }
        };
    }

    test_rotate_left_works_properly!(rotate_left_north, Orientation::North, Orientation::West);
    test_rotate_left_works_properly!(rotate_left_west, Orientation::West, Orientation::South);
    test_rotate_left_works_properly!(rotate_left_south, Orientation::South, Orientation::East);
    test_rotate_left_works_properly!(rotate_left_east, Orientation::East, Orientation::North);

    macro_rules! test_rotate_right_works_properly {
        ($name:ident, $input:expr, $expected:expr) => {
            #[test]
            fn $name() {
                assert_eq!($input.rotate_right(), $expected);
            }
        };
    }

    test_rotate_right_works_properly!(rotate_right_north, Orientation::North, Orientation::East);
    test_rotate_right_works_properly!(rotate_right_east, Orientation::East, Orientation::South);
    test_rotate_right_works_properly!(rotate_right_south, Orientation::South, Orientation::West);
    test_rotate_right_works_properly!(rotate_right_west, Orientation::West, Orientation::North);
}
