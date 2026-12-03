pub fn solve(input: &str, part: u8) -> Result<u128, String> {
    if input.is_empty() {
        return Err("expected at least one rotation".to_string());
    }
    let mut dial = 50_u64;
    let mut zeros = 0_u128;

    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        let (direction, distance) = line
            .split_at_checked(1)
            .ok_or_else(|| format!("line {}: expected L or R followed by a distance", index + 1))?;
        if direction != "L" && direction != "R" {
            return Err(format!("line {}: expected L or R", index + 1));
        }
        let distance: u64 = distance
            .parse()
            .map_err(|_| format!("line {}: invalid distance", index + 1))?;
        let full_turns = distance / 100;
        let remainder = distance % 100;

        if part == 2 {
            zeros += u128::from(full_turns);
            if (direction == "R" && remainder >= 100 - dial)
                || (direction == "L" && dial != 0 && remainder >= dial)
            {
                zeros += 1;
            }
        }

        dial = if direction == "R" {
            (dial + remainder) % 100
        } else {
            (dial + 100 - remainder) % 100
        };
        if part == 1 && dial == 0 {
            zeros += 1;
        }
    }
    Ok(zeros)
}

#[cfg(test)]
mod tests {
    use super::solve;

    const EXAMPLE: &str = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82\n";

    #[test]
    fn example_and_crossings() {
        assert_eq!(solve(EXAMPLE, 1), Ok(3));
        assert_eq!(solve(EXAMPLE, 2), Ok(6));
        assert_eq!(solve("L50\nL100\nR200\n", 2), Ok(4));
        assert_eq!(solve("R10000000000000000000\n", 2), Ok(100000000000000000));
    }

    #[test]
    fn rejects_bad_rotations() {
        assert!(solve("", 1).is_err());
        assert!(solve("X50\n", 1).is_err());
        assert!(solve("\n", 1).is_err());
        assert!(solve("R-1\n", 1).is_err());
    }
}
