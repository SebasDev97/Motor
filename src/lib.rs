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
        let a: f32 = 0.3;
        let b: f32 = 0.3;
        let epsilon: f32 = 0.001;

        // Act
        let result = approx_eq(a, b, epsilon);

        // Assert
        assert_eq!(result, expected);
    }

    #[test]
    fn difference_between_values_bigger_than_epsilon_returns_false() {
        // Arrange
        let expected: bool = false;
        let a: f32 = 0.3;
        let b: f32 = 0.6;
        let epsilon: f32 = 0.00001;

        // Act
        let result = approx_eq(a, b, epsilon);

        // Assert
        assert_eq!(result, expected);
    }

    #[test]
    fn difference_exactly_equal_to_epsilon_returns_true() {
        // Arrange
        let expected: bool = true;
        let a: f32 = 0.3;
        let b: f32 = 0.3;
        let epsilon: f32 = 0.0;

        // Act
        let result = approx_eq(a, b, epsilon);

        // Assert
        assert_eq!(result, expected);
    }
}
