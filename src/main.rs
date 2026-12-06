use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
    error::Error
};

fn main() -> Result<(), Box<dyn Error>> {
    let file = File::open("input")?;
    let mode = env::args().nth(1).unwrap_or_else(|| "1".to_string());

    let mut count = 0;
    let mut big_line = String::from("");

    for line in BufReader::new(file).lines() {
        let line = line?;
        if mode == "1" {
            count += count_minimum_instructions(&line);
        } else {
            big_line += &line;
        }
    }

    if mode != "1" {
        count = count_minimum_instructions(&big_line);
    }

    println!("Minimum number of instructions: {count}");

    Ok(())
}

fn count_minimum_instructions(input: &str) -> usize {
    let chars: Vec<char> = input.chars().collect();

    for length in 1..=chars.len() {
        let mut slots = vec![None; length];
        let mut matches = true;

        for (i, &ch) in chars.iter().enumerate() {
            if ch == '?' {
                continue;
            }

            let slot = &mut slots[i % length];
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
            return length;
        }
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    // w in test name stands for wildcard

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