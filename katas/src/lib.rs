pub fn add_n_numbers(n: u64) -> u64 {
    let mut total: u64 = 0;
    for number in 1..=n {
        total += number;
    }
    total
}

pub fn add_n_numbers_but_better(n: u64) -> u64 {
    ((n + 1) * n) / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_n_is_zero_returns_zero() {
        // Arrange
        let n: u64 = 0;
        let expected = 0;

        // Act
        let result = add_n_numbers(n);

        // Assert
        assert_eq!(result, expected);
    }

    #[test]
    fn add_n_is_one_returns_one() {
        // Arrange
        let n: u64 = 1;
        let expected = 1;

        // Act
        let result = add_n_numbers(n);

        // Assert
        assert_eq!(result, expected);
    }

    #[test]
    fn add_n_is_four_returns_ten() {
        // Arrange
        let n: u64 = 4;
        let expected = 10;

        // Act
        let result = add_n_numbers(n);

        // Assert
        assert_eq!(result, expected);
    }

    #[test]
    fn add_better_n_is_zero_returns_zero() {
        // Arrange
        let n: u64 = 0;
        let expected = 0;

        // Act
        let result = add_n_numbers_but_better(n);

        // Assert
        assert_eq!(result, expected);
    }

    #[test]
    fn add_better_n_is_one_returns_one() {
        // Arrange
        let n: u64 = 1;
        let expected = 1;

        // Act
        let result = add_n_numbers_but_better(n);

        // Assert
        assert_eq!(result, expected);
    }

    #[test]
    fn add_better_n_is_four_returns_ten() {
        // Arrange
        let n: u64 = 4;
        let expected = 10;

        // Act
        let result = add_n_numbers_but_better(n);

        // Assert
        assert_eq!(result, expected);
    }

    #[test]
    fn add_better_odd_n_returns_whole_integer() {
        // Arrange
        let n: u64 = 5;
        let expected = 15;

        // Act
        let result = add_n_numbers_but_better(n);

        // Assert
        assert_eq!(result, expected);
    }
}
