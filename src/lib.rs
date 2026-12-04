pub fn approx_eq(x: f32, y: f32, epsilon: f32) -> bool {
    let difference: f32 = x - y;

    difference.abs() <= epsilon
}

/// Linear interpolation:
/// The function does not clamp t for versatility in usage. t > 1.0 and t < 0 is possible.
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    let gap: f32 = b - a;

    a + (gap * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_values_returns_true() {
        // Arrange
        let expected: bool = true;
        let x: f32 = 0.3;
        let y: f32 = 0.3;
        let epsilon: f32 = 0.001;

        // Act
        let result: bool = approx_eq(x, y, epsilon);

        // Assert
        assert_eq!(result, expected);
    }

    #[test]
    fn difference_between_values_bigger_than_epsilon_returns_false() {
        // Arrange
        let expected: bool = false;
        let x: f32 = 0.3;
        let y: f32 = 0.6;
        let epsilon: f32 = 0.00001;

        // Act
        let result: bool = approx_eq(x, y, epsilon);

        // Assert
        assert_eq!(result, expected);
    }

    #[test]
    fn difference_exactly_equal_to_epsilon_returns_true() {
        // Arrange
        let expected: bool = true;
        let x: f32 = 0.3;
        let y: f32 = 0.3;
        let epsilon: f32 = 0.0;

        // Act
        let result: bool = approx_eq(x, y, epsilon);

        // Assert
        assert_eq!(result, expected);
    }

    #[test]
    fn argument_order_does_not_matter() {
        let x: f32 = 0.3;
        let y: f32 = 0.6;
        let epsilon: f32 = 0.00001;

        let expected: bool = approx_eq(x, y, epsilon);
        let result: bool = approx_eq(y, x, epsilon);

        assert_eq!(result, expected);
    }

    #[test]
    fn difference_between_negative_value_positive_value_bigger_than_epsilon_returns_false() {
        let x: f32 = -1.0;
        let y: f32 = 0.6;
        let epsilon: f32 = 0.00001;

        let expected: bool = false;

        let result: bool = approx_eq(x, y, epsilon);

        assert_eq!(result, expected);
    }

    #[test]
    fn lerp_with_zero_values_returns_zero() {
        let a: f32 = 0.0;
        let b: f32 = 0.0;
        let t: f32 = 1.0;
        let epsilon: f32 = 0.01;
        let expected: f32 = 0.0;
        let result: f32 = lerp(a, b, t);

        assert!(approx_eq(result, expected, epsilon));
    }

    #[test]
    fn lerp_with_normal_values_returns_correct_value() {
        let a: f32 = 100.0;
        let b: f32 = 120.0;
        let t: f32 = 0.5;
        let epsilon: f32 = 0.01;
        let expected: f32 = 110.0;
        let result: f32 = lerp(a, b, t);

        assert!(
            approx_eq(result, expected, epsilon),
            "result was `{result}`, expected was {expected}"
        );
    }

    #[test]
    fn lerp_with_t_one_returns_b() {
        let a: f32 = 100.0;
        let b: f32 = 120.0;
        let t: f32 = 1.0;
        let epsilon: f32 = 0.01;
        let expected: f32 = 120.0;
        let result: f32 = lerp(a, b, t);

        assert!(
            approx_eq(result, expected, epsilon),
            "result was `{result}`, expected was {expected}"
        );
    }

    #[test]
    fn lerp_with_t_two_returns_double_the_gap() {
        let a: f32 = 10.0;
        let b: f32 = 20.0;
        let t: f32 = 2.0;
        let epsilon: f32 = 0.01;
        let expected: f32 = 30.0;
        let result: f32 = lerp(a, b, t);

        assert!(
            approx_eq(result, expected, epsilon),
            "result was `{result}`, expected was {expected}"
        );
    }
}
