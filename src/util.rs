use num::{Integer, Num, NumCast, Saturating, Signed, clamp};

pub fn apply_shit<T, U>(this: T, delta: U, min: T, max: T) -> T
where
    T: Num + NumCast,
    U: Signed + NumCast,
{
    let this: i64 = NumCast::from(this).expect("Failed to cast this");
    let delta: i64 = NumCast::from(delta).expect("Failed to cast delta");
    let min: i64 = NumCast::from(min).expect("Failed to cast min");
    let max: i64 = NumCast::from(max).expect("Failed to cast max");

    let target = clamp(this + delta, min, max);

    NumCast::from(target).expect("Failed to cast target")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_apply_shit() {
        assert_eq!(apply_shit(5, 3, 0, 10), 8);
        assert_eq!(apply_shit(5, -3, 0, 10), 2);
        assert_eq!(apply_shit(5, 15, 0, 10), 10);
        assert_eq!(apply_shit(5, -15, 0, 10), 0);
    }
}
