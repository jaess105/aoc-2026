use std::collections::{HashMap, HashSet};

use crate::aoc::aoc_day::AocDayData;

pub fn day06() -> AocDayData {
    AocDayData::new(06, "resources/day06.txt".to_string(), solve_a, solve_b)
}

type Node = u16;

fn solve_b(input: &str) -> i64 {
    let grid = Grid::from(input);
    grid.layout();
    0
}

fn solve_a(input: &str) -> i64 {
    let grid = Grid::from(input);
    grid.find_middle()
}

#[derive(Debug, Default)]
struct Grid {
    edge: HashMap<Node, HashSet<Node>>,
}

impl Grid {
    fn layout(&self) {
        let corners = self
            .edge
            .iter()
            .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
            .collect::<Vec<_>>();
        let rim = self
            .edge
            .iter()
            .filter_map(|(k, v)| if v.len() == 3 { Some(*k) } else { None })
            .collect::<Vec<_>>();

        let mut left_anchor = corners.first().unwrap().clone();
        let mut map = HashMap::new();
        map.insert(left_anchor, (0, 0));

        let mut children = self.edge.get(&left_anchor).unwrap().iter();
        let mut current = children.next().unwrap().clone();

        let mut row = 0;
        let mut col = 1;

        map.insert(current, (row, col));

        // first row
        loop {
            col += 1;

            let next = if row == 0 || row == 40 {
                if let Some(next) = self
                    .edge
                    .get(&current)
                    .unwrap()
                    .iter()
                    .filter(|c| !map.contains_key(c) && (rim.contains(c) || corners.contains(c)))
                    .next()
                {
                    *next
                } else {
                    panic!();
                }
            } else {
                if let Some(next) = self
                    .edge
                    .get(&current)
                    .unwrap()
                    .iter()
                    .filter(|c| {
                        !map.contains_key(c)
                            && self
                                .edge
                                .get(c)
                                .unwrap()
                                .iter()
                                .filter(|n| map.contains_key(n))
                                .count()
                                == 2
                    })
                    .next()
                {
                    *next
                } else {
                    panic!();
                }
            };

            map.insert(next, (row, col));
            current = next;

            if col == 40 {
                assert!(corners.contains(&next) || rim.contains(&next));

                row += 1;
                col = 0;
                left_anchor = if let Some(left_anchor) = self
                    .edge
                    .get(&left_anchor)
                    .unwrap()
                    .iter()
                    .filter(|c| !map.contains_key(c))
                    .next()
                {
                    *left_anchor
                } else {
                    break;
                };
                assert!(corners.contains(&left_anchor) || rim.contains(&left_anchor));

                map.insert(left_anchor, (row, col));
                current = left_anchor;
            }
        }

        let len_x = map.values().map(|(x, _)| x.clone()).max().unwrap() + 1;
        let len_y = map.values().map(|(_, y)| y.clone()).max().unwrap() + 1;

        debug_assert_eq!(len_x, len_y);

        let mut map_vec = vec![vec![0; len_x]; len_y];

        for (&k, &(i, j)) in map.iter() {
            map_vec[i][j] = k;
        }

        let map_vec = find_orientation(&map_vec, |mv| {
            let map = Self::vec_to_map(&mv);
            Self::distance_is_right(&map)
            // mv[0][0] == 1000 && mv[0][40] == 1437 && mv[40][0] == 753 && mv[40][40] == 285
        })
        .unwrap();

        let map = Self::vec_to_map(&map_vec);

        debug_assert!(Self::distance_is_right(&map));

        let c1 = map.get(&1).unwrap();
        let offset = (47 - c1.0, 30 - c1.1);

        let target = map.get(&2026).unwrap();
        let target = (target.0 + offset.0, target.1 + offset.1);

        println!("{:?}", target);

        ()
    }

    fn vec_to_map(map_vec: &[Vec<u16>]) -> HashMap<u16, (usize, usize)> {
        map_vec
            .iter()
            .enumerate()
            .fold(HashMap::new(), |mut acc, (x, arr)| {
                for (y, el) in arr.iter().enumerate() {
                    acc.insert(*el, (x, y));
                }
                acc
            })
    }

    fn distance_is_right(map: &HashMap<u16, (usize, usize)>) -> bool {
        type T = (i64, i64);
        fn sub(t1: T, t2: T) -> T {
            (t1.0 - t2.0, t1.1 - t2.1)
        }

        let get = |n: u16| {
            let t = map.get(&n).unwrap();
            (t.0 as i64, t.1 as i64)
        };

        let c1 = get(1);
        let c2 = get(2);
        let c3 = get(3);

        let a1 = (47, 30);
        let a2 = (29, 59);
        let a3 = (56, 35);

        (sub(c1, c2) == sub(a1, a2)) && (sub(c1, c3) == sub(a1, a3)) && (sub(c2, c3) == sub(a2, a3))
    }

    fn find_middle(&self) -> i64 {
        // The outer grid has 4 nodes with 2 edges, which will be the corner pieces.
        // The edge pieces will have 3 edges.
        // All inner pieces will have 4 edges.

        // Algorithm:
        // 1. Find the 4 middle corner pieces.
        //    1. Go all directions only considering nodes at the edge (3 neighbors).
        //    2. This will give 8 paths. At one point there will only be 4 nodes, then we have the middle edge pieces.
        //       (At this point we know, the length they ware distant from the corner pieces, is also the distance for the middle piece.)
        // 2. Find the one node from which the minimal distance to all corner pieces is equidistant.
        //    2.1 Take all 4 corner pieces.
        //    2.2 From all corner pieces walk towards the middle (no edge nodes)
        //    2.3 Walk all nodes at the same time removing any node that has an edge as its neighbor (reduces the map a bit).
        //    2.4 When all paths have the same node on the same level, we have found the middle piece.

        let corners = self
            .edge
            .iter()
            .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
            .collect::<Vec<_>>();
        let rim = self
            .edge
            .iter()
            .filter_map(|(k, v)| if v.len() == 3 { Some(*k) } else { None })
            .collect::<Vec<_>>();

        // find the middle rim pieces.
        let middle_rim = {
            let mut middle_rim = corners.clone().into_iter().collect::<HashSet<_>>();
            let mut visited = middle_rim.clone();

            let mut count = 0;
            loop {
                count += 1;

                visited.extend(&middle_rim);
                middle_rim = middle_rim
                    .into_iter()
                    .flat_map(|c| self.edge.get(&c).unwrap())
                    .cloned()
                    .filter(|c| rim.contains(c) && !visited.contains(c))
                    .collect::<HashSet<_>>();
                if middle_rim.len() == 4 {
                    println!("Distance to middle will be {count}");
                    break middle_rim;
                }
            }
        };

        let inner_neighbors_with_occurrence = |nodes: &HashSet<u16>| -> HashSet<u16> {
            let all_neighbors = nodes
                .iter()
                .flat_map(|c| self.edge.get(c).unwrap())
                .cloned()
                .collect::<Vec<_>>();
            let neighbors: HashSet<u16> = all_neighbors
                .clone()
                .into_iter()
                .filter(|c| !corners.contains(&c) && !rim.contains(&c))
                .collect();

            // println!("All neighbors: {all_neighbors:?}");
            println!("Neighbors: {neighbors:?}");

            neighbors
        };

        let mut iteration = 0;
        let mut curr_nodes = middle_rim.into_iter().fold(HashMap::new(), |mut acc, c| {
            acc.insert(c, inner_neighbors_with_occurrence(&HashSet::from([c])));
            acc
        });
        loop {
            iteration += 1;
            println!("Iteration: {iteration}");
            if curr_nodes.len() == 0 {
                panic!()
            }

            let intersection = curr_nodes
                .iter()
                .map(|(_, neighbors)| neighbors)
                .cloned()
                .reduce(|acc, next| acc.intersection(&next).cloned().collect::<HashSet<_>>())
                .unwrap();

            if intersection.len() >= 1 {
                break *intersection.iter().next().unwrap() as i64;
            }
            if iteration > 20 {
                panic!()
            }

            curr_nodes = curr_nodes
                .into_iter()
                .fold(HashMap::new(), |mut acc, (c, n)| {
                    acc.insert(c, inner_neighbors_with_occurrence(&n));
                    acc
                });
        }
    }

    fn from(input: &str) -> Self {
        let mut grid = Self::default();
        for line in input.split("\n") {
            let split: Vec<_> = line.split("-").collect();
            let src = split[0].parse::<Node>().unwrap();
            for dest in split[1].split(",").map(|n| n.parse::<Node>().unwrap()) {
                grid.add_edge(src, dest);
            }
        }

        grid
    }

    fn add_edge(&mut self, src: Node, dest: Node) {
        self.edge.entry(src).or_default().insert(dest);
        self.edge.entry(dest).or_default().insert(src);
    }
}

fn find_orientation<T: Clone>(
    grid: &[Vec<T>],
    fits: impl Fn(&[Vec<T>]) -> bool,
) -> Option<Vec<Vec<T>>> {
    let mut g = grid.to_vec();
    for _ in 0..2 {
        for _ in 0..4 {
            if fits(&g) {
                return Some(g);
            }
            g = rotate_right(&g);
        }
        g.reverse();
    }
    None
}

fn flip_vertical<T>(grid: &mut Vec<Vec<T>>) {
    grid.reverse();
}

fn transpose<T: Clone>(grid: &[Vec<T>]) -> Vec<Vec<T>> {
    if grid.is_empty() {
        return Vec::new();
    }
    let cols = grid[0].len();
    (0..cols)
        .map(|c| grid.iter().map(|row| row[c].clone()).collect())
        .collect()
}

fn rotate_right<T: Clone>(grid: &[Vec<T>]) -> Vec<Vec<T>> {
    (0..grid[0].len())
        .map(|c| grid.iter().rev().map(|row| row[c].clone()).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::day06;
    use super::solve_a;
    use super::solve_b;

    const TEST_INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_b() {
        let day = day06();
        day.run_b();
    }

    #[test]
    fn test_a() {
        let result = solve_a(TEST_INPUT.into());
        assert_eq!(result, 6);
    }
}
