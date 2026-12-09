use std::{collections::HashMap, fmt::Display};

use regex::Regex;

// A struct for the coordinates
#[derive(Debug)]
pub struct Coords(i32, i32);

impl Display for Coords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&format!("{},{}", self.0, self.1))
    }
}

#[derive(Debug)]
enum Location {
    At(Coords),
    Relative(String, Coords),
    Between(String, String),
}

/// Find the possition of the shovel
/// # Panics
///  - If either of the three regex do not compile
///  - If a coord cannot be parsed
///  - If shovel is not found
#[must_use]
pub fn day_7_task_1_find_shovel(input: &str, needle: &str) -> Coords {
    let locations = parse_locations(input);
    // Get that shovel
    let Some(shovel_location) = locations.get(needle) else {
        return Coords(0, 0);
    };
    find_coords(shovel_location, &locations)
}

fn parse_locations(input: &str) -> HashMap<String, Location> {
    let is_at_regex =
        Regex::new(r"^(?<location>[A-Z]+)\sis at\s(?<x>[\+\-]?\d+),(?<y>[\+\-]?\d+)$").unwrap();
    let is_relative = Regex::new(
        r"^(?<location>[A-Z]+)\sis\s(?<x>[\+\-]?\d+),(?<y>[\+\-]?\d+)\sfrom\s(?<location_other>[A-Z]+)$",
    ).unwrap();
    let is_between = Regex::new(
        r"^(?<location>[A-Z]+)\sis between\s(?<location_a>[A-Z]+)\sand\s(?<location_b>[A-Z]+)$",
    )
    .unwrap();
    let mut locations = HashMap::<String, Location>::new();
    for line in input.lines() {
        let line = line.trim();
        // IS AT
        let capture = is_at_regex.captures(line);
        if let Some(groups) = capture {
            let location = &groups["location"];
            let x = &groups["x"];
            let y = &groups["y"];
            let relation = Location::At(Coords(x.parse().unwrap(), y.parse().unwrap()));
            locations.insert(location.to_string(), relation);
        }
        let capture = is_relative.captures(line);
        if let Some(groups) = capture {
            let location = &groups["location"];
            let x = &groups["x"];
            let y = &groups["y"];
            let location_other = &groups["location_other"];
            let relation = Location::Relative(
                location_other.to_string(),
                Coords(x.parse().unwrap(), y.parse().unwrap()),
            );
            locations.insert(location.to_string(), relation);
        }
        let capture = is_between.captures(line);
        if let Some(groups) = capture {
            let location = &groups["location"];
            let location_a = &groups["location_a"];
            let location_b = &groups["location_b"];
            let relation = Location::Between(location_a.to_string(), location_b.to_string());
            locations.insert(location.to_string(), relation);
        }
    }
    locations
}

fn find_coords(location: &Location, locations: &HashMap<String, Location>) -> Coords {
    println!("Looking for {location:?}");
    match location {
        Location::At(coords) => Coords(coords.0, coords.1),
        Location::Relative(other_location_key, coords) => {
            let other_location = locations
                .get(other_location_key)
                .unwrap_or_else(|| panic!("Could not find {other_location_key}"));
            let other_coords = find_coords(other_location, locations);
            Coords(other_coords.0 + coords.0, other_coords.1 + coords.1)
        }
        Location::Between(location_key_a, location_key_b) => {
            let location_a = locations
                .get(location_key_a)
                .unwrap_or_else(|| panic!("Could not find location {location_key_a}"));
            let location_b = locations
                .get(location_key_b)
                .unwrap_or_else(|| panic!("Could not find location {location_key_a}"));
            let coords_a = find_coords(location_a, locations);
            let coords_b = find_coords(location_b, locations);
            Coords(
                i32::midpoint(coords_a.0, coords_b.0),
                i32::midpoint(coords_a.1, coords_b.1),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let intput = include_str!("../assets/day7_example");
        let shovel = Coords(10185, 13797);
        let result = day_7_task_1_find_shovel(&intput, "SHOVEL");
        assert_eq!(result.0, shovel.0);
        assert_eq!(result.1, shovel.1);
    }
}
