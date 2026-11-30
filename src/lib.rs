pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
    if min > max {
        panic!("Min value cannot be greater than max value")
    }

    if value < min {
        return min;
    } else if value > max {
        return max;
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_value_within_range_is_unchanged() {
        let result = clamp(3.0, 2.0, 4.0);
        assert_eq!(result, 3.0);
    }

    #[test]
    fn clamp_value_below_minimum_becomes_minimum() {
        let result = clamp(1.0, 2.0, 4.0);
        assert_eq!(result, 2.0);
    }
    #[test]
    fn clamp_with_all_same_values_returns_that_value() {
        let result = clamp(4.0, 4.0, 4.0);
        assert_eq!(result, 4.0);
    }

    #[test]
    fn clamp_value_above_maximum_becomes_maximum() {
        let result = clamp(5.0, 2.0, 4.0);
        assert_eq!(result, 4.0);
    }

    #[test]
    #[should_panic(expected = "Min value cannot be greater than max value")]
    fn clamp_min_greater_than_max_should_panic() {
        let _result = clamp(2.0, 5.0, 3.0);
    }
}
