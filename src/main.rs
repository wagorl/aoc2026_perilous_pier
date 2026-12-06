use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
    error::Error
};

fn main() -> Result<(), Box<dyn Error>> {
    let file = File::open("input")?;
    let per_line = env::args().nth(1).as_deref().unwrap_or("1") == "1";

    let mut count = 0;
    let mut combined = String::new();

    for line in BufReader::new(file).lines() {
        let line = line?;
        if per_line {
            count += count_minimum_instructions(&line);
        } else {
            combined.push_str(&line);
        }
    }

    if !per_line {
        count = count_minimum_instructions(&combined);
    }

    println!("Minimum number of instructions: {count}");
    Ok(())
}

fn count_minimum_instructions(input: &str) -> usize {
    let chars: Vec<char> = input.chars().collect();

    for period_length in 1..=chars.len() {
        let mut slots = vec![None; period_length];
        let mut matches = true;

        for (i, &ch) in chars.iter().enumerate() {
            if ch == '?' {
                continue;
            }

            let slot = &mut slots[i % period_length];
            match slot {
                Some(previous) if *previous != ch => {
                    matches = false;
                    break;
                }
                None => *slot = Some(ch),
                _ => {}
            }
        }

        if matches {
            return period_length;
        }
    }

    0 // the input was empty
}

#[cfg(test)]
mod tests {
    use super::*;

    // w in test name stands for wildcard

    #[test]
    fn test_count_minimum_instr_empty() {
        assert_eq!(
            count_minimum_instructions(""),
            0
        );
    }

    #[test]
    fn test_count_minimum_instr_r() {
        assert_eq!(
            count_minimum_instructions("r"),
            1
        );
    }

    #[test]
    fn test_count_minimum_instr_w() {
        assert_eq!(
            count_minimum_instructions("?"),
            1
        );
    }

    #[test]
    fn test_count_minimum_instr_rgbrgbrgbr() {
        assert_eq!(
            count_minimum_instructions("rgbrgbrgbr"),
            3
        );
    }

    #[test]
    fn test_count_minimum_instr_wrv() {
        assert_eq!(
            count_minimum_instructions("?rv"),
            2
        );
    }

    #[test]
    fn test_count_minimum_instr_owwvwwwy() {
        assert_eq!(
            count_minimum_instructions("o??v???y"),
            5
        );
    }

    #[test]
    fn test_count_minimum_instr_wwbgwvww() {
        assert_eq!(
            count_minimum_instructions("??bg?v??"),
            4
        );
    }

    #[test]
    fn test_count_minimum_instr_wwbwwwww() {
        assert_eq!(
            count_minimum_instructions("??b?????"),
            1
        );
    }

    #[test]
    fn test_count_minimum_instr_www() {
        assert_eq!(
            count_minimum_instructions("???"),
            1
        );
    }
}