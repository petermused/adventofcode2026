#![expect(dead_code)]

use std::cmp::Reverse;
use std::collections::HashMap;
use std::error::Error;

use thiserror::Error;

#[derive(Clone, Copy)]
struct Entry {
    id: i32,
    count: usize,
}

#[derive(Debug, Error)]
#[error("not enough ids in input")]
struct NotEnoughIdsError;

fn solve<K, F>(input: &str, key: F) -> Result<i32, Box<dyn Error>>
where
    K: Ord,
    F: Fn(usize) -> K,
{
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for line in input.lines() {
        let id: i32 = line.parse()?;
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut first: Option<Entry> = None;
    let mut second: Option<Entry> = None;
    let mut third: Option<Entry> = None;

    for (id, count) in counts {
        let count_key = key(count);

        if first
            .map(|entry| count_key >= key(entry.count))
            .unwrap_or(true)
        {
            third = second;
            second = first;
            first = Some(Entry { id, count });
        } else if second
            .map(|entry| count_key >= key(entry.count))
            .unwrap_or(true)
        {
            third = second;
            second = Some(Entry { id, count });
        } else if third
            .map(|entry| count_key >= key(entry.count))
            .unwrap_or(true)
        {
            third = Some(Entry { id, count });
        }
    }

    let first_id = first.map(|entry| entry.id).ok_or(NotEnoughIdsError)?;
    let second_id = second.map(|entry| entry.id).ok_or(NotEnoughIdsError)?;
    let third_id = third.map(|entry| entry.id).ok_or(NotEnoughIdsError)?;

    Ok(first_id * second_id * third_id)
}

pub fn solve_part1(input: &str) -> Result<i32, Box<dyn Error>> {
    solve(input, |count| count)
}

pub fn solve_part2(input: &str) -> Result<i32, Box<dyn Error>> {
    solve(input, Reverse)
}
