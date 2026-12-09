use std::collections::{HashMap, HashSet};

#[must_use]
pub fn day_6_task_1_find_the_light_in_the_middle(input: &str) -> u32 {
    let (edge, grid) = create_grid(&input);
    let middle = edge / 2;
    grid[(middle * edge) + middle]
}

#[must_use]
pub fn day_6_task_2_find_2026(input: &str) -> u32 {
    let (edge, grid) = create_grid(&input);
    let middle = (edge / 2) as i32;
    let coord_1 = (47i32, 30i32);
    let coord_2 = (29i32, 59i32);
    let coord_3 = (56i32, 35i32);
    let coords = vec![coord_1, coord_2, coord_3];
    let index_of_1 = grid
        .iter()
        .enumerate()
        .find(|e| *e.1 == 1)
        .map(|e| e.0)
        .unwrap();
    let y = index_of_1 % edge;
    let x = index_of_1 / edge;
    let id_1 = (x as i32, y as i32);
    println!("index_of_1 is {index_of_1} with {x}:{y}");
    println!("Just checking {}", grid[(x * edge) + y]);
    fn rotation(c: (i32, i32)) -> (i32, i32) {
        (c.1, c.0)
    }
    let offset = [coord_1]
        .iter()
        .map(|c| (c.0 - middle, c.1 - middle))
        .map(rotation)
        .map(|c| (c.0 + middle, c.1 + middle))
        .fold(id_1, |id, coord| (id.0 - coord.0, id.1 - coord.1));
    println!("this should be 26 {} and 34 {}", offset.0, offset.1);
    let index_2026 = grid
        .iter()
        .enumerate()
        .find(|e| *e.1 == 2026)
        .map(|e| e.0)
        .unwrap();
    let y_2026 = index_2026 % edge;
    let x_2026 = index_2026 / edge;
    let id_2026 = (x_2026 as i32, y_2026 as i32);
    let result_2026 = [id_1, id_2026]
        .iter()
        .map(|c| (c.0 - middle, c.1 - middle))
        .map(rotation)
        .map(|c| (c.0 + middle, c.1 + middle))
        .collect::<Vec<_>>();
    for i in result_2026 {
        println!("This <<{i:?}>>");
    }
    for coord in coords
        .iter()
        .map(|c| (c.0 - middle, c.1 - middle))
        .map(rotation)
        .map(|c| (c.0 + middle, c.1 + middle))
        .map(|c| (c.0 + offset.0, c.1 + offset.1))
    {
        println!("Coord {:?}", coord);
        println!("Is {}", grid[((coord.0 * edge as i32) + coord.1) as usize]);
    }
    0
}

fn create_grid(input: &str) -> (usize, Vec<u32>) {
    let lines = input.trim().lines();
    // Find connections
    let mut connections = HashMap::<u32, Vec<u32>>::new();
    for line in lines {
        let mut split = line.split("-");
        let node_a = split.next().unwrap().parse::<u32>().unwrap();
        let connected_nodes = split.next().unwrap().split(",").collect::<Vec<_>>();
        for connected_node in connected_nodes {
            let node_b = connected_node.parse::<u32>().unwrap();
            let node_a_entry = connections.entry(node_a).or_insert(Vec::new());
            node_a_entry.push(node_b);
            let node_b_entry = connections.entry(node_b).or_insert(Vec::new());
            node_b_entry.push(node_a);
        }
    }
    // Create a grid
    let length = connections.len();
    let edge = length.isqrt();
    let mut grid = vec![0u32; length];
    // Set the corner
    grid[0] = connections
        .iter()
        .filter(|(_, value)| value.len() == 2)
        .fold(0u32, |_, b| *b.0);
    let mut seen = HashSet::<u32>::new();
    seen.insert(grid[0]);
    for i in 0..edge {
        for j in 0..edge {
            if i == 0 {
                // Top row
                if j == 0 {
                    continue;
                }
                let left = grid[(i * edge) + j - 1];
                let possible = connections.get(&left).unwrap();
                for current in possible {
                    let Some(connection_connections) = connections.get(current) else {
                        continue;
                    };
                    if connection_connections.len() > 3 {
                        continue;
                    }
                    if seen.contains(current) {
                        continue;
                    }
                    grid[(i * edge) + j] = *current;
                    seen.insert(*current);
                    break;
                }
            } else if j == 0 {
                // Left
                let top = grid[((i - 1) * edge) + j];
                let possible = connections.get(&top).unwrap();
                for current in possible {
                    let Some(connection_connections) = connections.get(current) else {
                        continue;
                    };
                    if connection_connections.len() > 3 {
                        continue;
                    }
                    if seen.contains(current) {
                        continue;
                    }
                    grid[(i * edge) + j] = *current;
                    seen.insert(*current);
                }
            } else {
                // Other
                let top = grid[((i - 1) * edge) + j];
                let left = grid[((i) * edge) + j - 1];
                let possible_a = connections.get(&top).unwrap();
                let possible_b = connections.get(&left).unwrap();
                for current in possible_b {
                    if !possible_a.contains(current) {
                        continue;
                    }
                    if seen.contains(current) {
                        continue;
                    }
                    grid[(i * edge) + j] = *current;
                    seen.insert(*current);
                }
            }
        }
    }
    // Return grid
    (edge, grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // 4--9--2
        // |  |  |
        // 1--6--5
        // |  |  |
        // 3--8--7
        //
        let input = "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
            ";
        let result = day_6_task_1_find_the_light_in_the_middle(&input);
        assert_eq!(result, 6);
    }
}
