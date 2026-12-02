use std::{collections::HashMap, error::Error};

use thiserror::Error;

struct Robot {
    position: usize,
    total_distance: i32,
}

impl Robot {
    const NUM_WAYPOINTS: usize = 6;
    const WAYPOINTS: &str = "roygbvroygbv";

    fn new() -> Self {
        Self {
            position: 0,
            total_distance: 0,
        }
    }

    fn upcoming_waypoints(&self) -> &str {
        &Self::WAYPOINTS[self.position + 1..self.position + 1 + Self::NUM_WAYPOINTS]
    }

    fn travel_to_waypoint(&mut self, waypoint: char) -> Result<(), InvalidCharacterError> {
        let distance = 1 + self
            .upcoming_waypoints()
            .find(waypoint)
            .ok_or(InvalidCharacterError)?;

        self.total_distance += distance as i32;
        self.position = (self.position + distance) % Self::NUM_WAYPOINTS;

        Ok(())
    }
}

#[derive(Debug, Error)]
#[error("invalid character")]
struct InvalidCharacterError;

pub fn solve_part1(input: &str) -> Result<i32, Box<dyn Error>> {
    let mut robot = Robot::new();

    let program = input.trim();
    for waypoint in program.chars() {
        robot.travel_to_waypoint(waypoint)?;
    }

    Ok(robot.total_distance)
}

pub fn solve_part2(input: &str) -> Result<i32, Box<dyn Error>> {
    let mut robot = Robot::new();

    let mut waypoint_counts: HashMap<char, usize> = HashMap::new();
    let program = input.trim();
    for waypoint in program.chars() {
        *waypoint_counts.entry(waypoint).or_insert(0) += 1;
    }

    for _ in 0..program.len() {
        let upcoming_waypoints = robot.upcoming_waypoints();
        for waypoint in upcoming_waypoints.chars().rev() {
            if let Some(waypoint_count) = waypoint_counts.get_mut(&waypoint)
                && *waypoint_count > 0
            {
                robot.travel_to_waypoint(waypoint)?;
                *waypoint_count -= 1;
                break;
            }
        }
    }

    Ok(robot.total_distance)
}
