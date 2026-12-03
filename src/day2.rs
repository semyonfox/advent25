pub fn solve(input: &str, part: u8) -> Result<u128, String> {
    let mut total = 0_u128;
    for (index, range) in input.trim().split(',').enumerate() {
        let (lower, upper) = range
            .split_once('-')
            .ok_or_else(|| format!("range {}: expected lower-upper", index + 1))?;
        let lower: u64 = lower
            .trim()
            .parse()
            .map_err(|_| format!("range {}: invalid lower bound", index + 1))?;
        let upper: u64 = upper
            .trim()
            .parse()
            .map_err(|_| format!("range {}: invalid upper bound", index + 1))?;
        if lower > upper {
            return Err(format!(
                "range {}: lower bound exceeds upper bound",
                index + 1
            ));
        }
        for number in lower..=upper {
            if is_invalid(number, part) {
                total += u128::from(number);
            }
        }
    }
    Ok(total)
}

fn is_invalid(number: u64, part: u8) -> bool {
    let text = number.to_string();
    let digits = text.as_bytes();
    let repeat_counts = if part == 1 { 2..=2 } else { 2..=digits.len() };
    repeat_counts.into_iter().any(|repeats| {
        digits.len().is_multiple_of(repeats)
            && digits
                .chunks(digits.len() / repeats)
                .all(|chunk| chunk == &digits[..digits.len() / repeats])
    })
}

#[cfg(test)]
mod tests {
    use super::solve;

    const EXAMPLE: &str = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

    #[test]
    fn example_and_repeated_patterns() {
        assert_eq!(solve(EXAMPLE, 1), Ok(1227775554));
        assert_eq!(solve(EXAMPLE, 2), Ok(4174379265));
        assert_eq!(solve("111-111,1212-1212,123123-123123", 2), Ok(124446));
        assert_eq!(solve("111-111,1212-1212,123123-123123", 1), Ok(124335));
    }

    #[test]
    fn rejects_bad_ranges() {
        assert!(solve("22-11", 1).is_err());
        assert!(solve("1-2,", 1).is_err());
        assert!(solve("", 1).is_err());
    }
}
