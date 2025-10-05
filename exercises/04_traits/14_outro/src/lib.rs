use std::ops::Add;

// TODO: Define a new `SaturatingU16` type.
//   It should hold a `u16` value.
//   It should provide conversions from `u16`, `u8`, `&u16` and `&u8`.
//   It should support addition with a right-hand side of type
//   SaturatingU16, u16, &u16, and &SaturatingU16. Addition should saturate at the
//   maximum value for `u16`.
//   It should be possible to compare it with another `SaturatingU16` or a `u16`.
//   It should be possible to print its debug representation.
//
// Tests are located in the `tests` folder—pay attention to the visibility of your types and methods.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct SaturatingU16 {
    value: u16
}

impl From<u16> for SaturatingU16 {
    fn from(value: u16) -> Self {
        Self { value }
    }
}

impl From<u8> for SaturatingU16 {
    fn from(value: u8) -> Self {
        Self { value: value.into() }
    }
}

impl From<&u16> for SaturatingU16 {
    fn from(value: &u16) -> Self {
        Self { value: *value }
    }
}

impl From<&u8> for SaturatingU16 {
    fn from(value: &u8) -> Self {
        Self { value: *value as u16 }
    }
}

impl Add for SaturatingU16 {
    type Output = SaturatingU16;

    fn add(self, rhs: Self) -> Self::Output {
        SaturatingU16 { value: self.value.saturating_add(rhs.value) }
    }
}

impl Add<u16> for SaturatingU16 {
    type Output = SaturatingU16;

    fn add(self, rhs: u16) -> Self::Output {
        SaturatingU16 { value: self.value.saturating_add(rhs) }
    }
}

impl Add<&u16> for SaturatingU16 {
    type Output = SaturatingU16;

    fn add(self, rhs: &u16) -> Self::Output {
        SaturatingU16 { value: self.value.saturating_add(*rhs) }
    }
}

impl Add<&SaturatingU16> for SaturatingU16 {
    type Output = SaturatingU16;

    fn add(self, rhs: &SaturatingU16) -> Self::Output {
        SaturatingU16 { value: self.value.saturating_add(rhs.value) }
    }
}

impl PartialEq<u16> for SaturatingU16 {
    fn eq(&self, other: &u16) -> bool {
        self.value == *other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from() {
        let from: SaturatingU16 = SaturatingU16::from(5u16);
        let from: SaturatingU16 = SaturatingU16::from(5u8);
        let from: SaturatingU16 = SaturatingU16::from(&5u16);
        let from: SaturatingU16 = SaturatingU16::from(&5u8);
    }

    #[test]
    fn add() {
        assert_eq!(SaturatingU16 { value: 20 }, SaturatingU16 { value: 10 } + SaturatingU16 { value: 10 });
        assert_eq!(SaturatingU16 { value: 20 }, SaturatingU16 { value: 10 } + 10u16);
        assert_eq!(SaturatingU16 { value: 20 }, SaturatingU16 { value: 10 } + &10u16);
        assert_eq!(SaturatingU16 { value: 20 }, SaturatingU16 { value: 10 } + &SaturatingU16 { value: 10 });

        assert_eq!(SaturatingU16 { value: u16::MAX }, SaturatingU16 { value: 10 } + SaturatingU16 { value: u16::MAX - 1 })
    }

    #[test]
    fn compare() {
        assert_eq!(SaturatingU16 { value: 99 }, SaturatingU16 { value: 99 });
        assert_eq!(SaturatingU16 { value: 99 }, 99u16);
    }
}