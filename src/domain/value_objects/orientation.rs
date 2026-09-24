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

// Implementing TryFrom means we get for free TryInto
impl TryFrom<char> for Orientation {
    type Error = OrientationError;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'N' => Ok(Orientation::North),
            'W' => Ok(Orientation::West),
            'S' => Ok(Orientation::South),
            'E' => Ok(Orientation::East),
            _ => Err(OrientationError::UnKnown)
        }
    }
}

impl From<Orientation> for char {
    fn from(orientation: Orientation) -> char {
        match orientation {
            Orientation::North => 'N',
            Orientation::West => 'W',
            Orientation::South => 'S',
            Orientation::East => 'E',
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

    macro_rules! test_try_from_works_properly {
        ($name:ident, $input:expr, $expected:expr) => {
            #[test]
            fn $name() {
                assert_eq!(Orientation::try_from($input), Ok($expected));
            }
        };
    }

    test_try_from_works_properly!(try_from_works_with_north, 'N', Orientation::North);
    test_try_from_works_properly!(try_from_works_with_west, 'W', Orientation::West);
    test_try_from_works_properly!(try_from_works_with_south, 'S', Orientation::South);
    test_try_from_works_properly!(try_from_works_with_east, 'E', Orientation::East);

    #[test]
    fn from_str_returns_error_if_unknown_orientation() {
        assert_eq!(Orientation::try_from('I'), Err(OrientationError::UnKnown));
    }

    macro_rules! test_from_works_properly {
        ($name:ident, $input:expr, $expected:expr) => {
            #[test]
            fn $name() {
                assert_eq!(char::from($input), $expected);
            }
        };
    }

    test_from_works_properly!(from_works_with_north, Orientation::North, 'N');
    test_from_works_properly!(from_works_with_west, Orientation::West, 'W');
    test_from_works_properly!(from_works_with_south, Orientation::South, 'S');
    test_from_works_properly!(from_works_with_east, Orientation::East, 'E');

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
