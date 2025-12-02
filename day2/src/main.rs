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

    for line in lines {
        // Should only be one
        for id in line.split(",") {
            let split_id: Vec<_> = id.split("-").collect();
            let first_id = split_id.first().unwrap();
            let last_id = split_id.get(1).unwrap();

            let first_id_num = first_id.parse::<usize>().unwrap();
            let last_id_num = last_id.parse::<usize>().unwrap();

            for i in first_id_num..(last_id_num + 1) {
                let i_str = i.to_string();
                if i_str.len() % 2 == 0 {
                    let (first, second) = i_str.split_at(i_str.len() / 2);
                    if first == second {
                        total += i;
                    }
                }
            }
        }
    }

    Ok(total)
}

fn part2(lines: Lines) -> Result<usize> {
    let mut total = 0;

    for line in lines {
        // Should only be one
        for id in line.split(",") {
            let split_id: Vec<_> = id.split("-").collect();
            let first_id = split_id.first().unwrap();
            let last_id = split_id.get(1).unwrap();

            let first_id_num = first_id.parse::<usize>().unwrap();
            let last_id_num = last_id.parse::<usize>().unwrap();

            for i in first_id_num..(last_id_num + 1) {
                let i_str = i.to_string();
                let max_seq_len = i_str.len() / 2;
                for seq_len in 1..max_seq_len + 1 {
                    let char_input: Vec<_> = i_str.chars().collect();
                    let mut test_seq: Vec<&char> = Vec::new();

                    let mut invalid_id = true;

                    for (index, _) in char_input.clone().into_iter().enumerate().step_by(seq_len) {
                        let mut seq: Vec<&char> = vec![];
                        if index + seq_len > i_str.len() {
                            invalid_id = false;
                            break;
                        }
                        for j in 0..seq_len {
                            let char_to_push = match char_input.get(index + j) {
                                Some(x) => x,
                                None => panic!(
                                    "Invalid value: {:?}, index {:?}+{:?} (seq len: {:?})",
                                    i, index, j, seq_len
                                ),
                            };
                            seq.push(char_to_push);
                        }
                        if index == 0 {
                            test_seq = seq.clone();
                        } else if seq != test_seq {
                            invalid_id = false;
                            break;
                        }
                    }

                    if invalid_id {
                        println!("Invalid: {:?}", i);
                        total += i;
                        break;
                    }
                }
            }
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!(part1(include_str!("pt1_example.txt").lines())?, 1227775554);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        assert_eq!(part2(include_str!("pt2_example.txt").lines())?, 4174379265);
        Ok(())
    }
}
