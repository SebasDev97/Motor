pub fn approx_eq(x: f32, y: f32, epsilon: f32) -> bool {
    let difference = x - y;

    difference.abs() <= epsilon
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
}
