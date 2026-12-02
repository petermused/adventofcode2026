use std::error::Error;

mod days;

use days::*;

fn main() -> Result<(), Box<dyn Error>> {
    let input = include_str!("input.txt");

    let part1_answer = day02::solve_part1(input)?;
    let part2_answer = day02::solve_part2(input)?;

    println!("part 1: {part1_answer}");
    println!("part 2: {part2_answer}");

    Ok(())
}
