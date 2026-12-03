pub fn solve(input: &str) -> Result<u128, String> {
    if input.is_empty() {
        return Err("expected at least one battery bank".to_string());
    }
    let mut total = 0_u128;
    for (index, line) in input.lines().enumerate() {
        let digits = line.as_bytes();
        if digits.len() < 2 || !digits.iter().all(|digit| digit.is_ascii_digit()) {
            return Err(format!("line {}: expected at least two digits", index + 1));
        }
        let mut best_first = digits[0] - b'0';
        let mut best_pair = 0_u8;
        for &digit in &digits[1..] {
            best_pair = best_pair.max(best_first * 10 + digit - b'0');
            best_first = best_first.max(digit - b'0');
        }
        total += u128::from(best_pair);
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn ordered_pairs() {
        let example = "987654321111111\n811111111111119\n234234234234278\n818181911112111\n";
        assert_eq!(solve(example), Ok(357));
        assert_eq!(solve("19\n91\n"), Ok(110));
        assert_eq!(solve("10\n09\n00\n"), Ok(19));
    }

    #[test]
    fn rejects_short_or_invalid_bank() {
        assert!(solve("").is_err());
        assert!(solve("1").is_err());
        assert!(solve("1x").is_err());
        assert!(solve("\n").is_err());
    }
}
