use anyhow::Result;
use std::str::Lines;

fn main() -> Result<()> {
    let p1_res = part1(include_str!("input.txt").lines())?;
    let p2_res = part2(include_str!("input.txt").lines())?;

    println!("Part 1: {p1_res}");
    println!("Part 2: {p2_res}");
    Ok(())
}

fn part1(lines: Lines) -> Result<usize> {
    let mut total = 0;
    let mut position = 50;

    for line in lines {
        let old_pos = position;
        let (direction, unparsed_amount) = line.split_at(1);
        // amount can be > 100
        let amount = unparsed_amount.parse::<i32>().unwrap() % 100;
        match direction {
            "L" => {
                let new_pos = position - amount;
                if new_pos < 0 {
                    position = 100 + new_pos;
                } else {
                    position = new_pos;
                }
            }
            "R" => {
                let new_pos = position + amount;
                if new_pos >= 100 {
                    position = new_pos - 100;
                } else {
                    position = new_pos;
                }
            }
            _ => panic!("bad"),
        };
        if position == 0 {
            total += 1;
        }
        // println!("{direction} {amount}: at {old_pos}, now at {position}");
    }

    Ok(total)
}

fn part2(lines: Lines) -> Result<usize> {
    let mut total: usize = 0;
    let mut position = 50;

    for line in lines {
        let old_pos = position;
        let (direction, unparsed_amount) = line.split_at(1);
        // amount can be > 100
        let full_amount = unparsed_amount.parse::<i32>().unwrap();
        let amount = full_amount % 100;
        let num_rotations = (full_amount - amount) / 100;
        match direction {
            "L" => {
                let new_pos = position - amount;
                if new_pos < 0 {
                    position = 100 + new_pos;
                    if old_pos != 0 && position != 0 {
                        total += 1;
                    }
                } else {
                    position = new_pos;
                }
                total += num_rotations as usize;
            }
            "R" => {
                let new_pos = position + amount;
                if new_pos >= 100 {
                    position = new_pos - 100;
                    if old_pos != 0 && position != 0 {
                        total += 1;
                    }
                } else {
                    position = new_pos;
                }
                total += num_rotations as usize;
            }
            _ => panic!("bad"),
        };

        if position == 0 {
            total += 1;
        }
        println!("{direction} {full_amount}: at {old_pos}, now at {position}");
    }

    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!(part1(include_str!("pt1_example.txt").lines())?, 3);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        assert_eq!(part2(include_str!("pt2_example.txt").lines())?, 6);
        Ok(())
    }
}
