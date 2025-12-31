use std::{collections::hash_map::Entry, time::Instant};

use rustc_hash::{FxHashMap, FxHashSet};

const INPUT: &str = include_str!("inputs/day05.txt");

struct Tunnel {
    start: usize,
    end: usize,
}

impl Tunnel {
    fn new(start: usize) -> Self {
        Self { start, end: 0 }
    }

    fn end(&mut self, end: usize) {
        self.end = end;
    }

    fn next(&self, cur: usize) -> usize {
        if self.start == cur {
            self.end
        } else {
            self.start
        }
    }
}

fn parse(input: &str) -> (Vec<char>, FxHashMap<char, Tunnel>) {
    (
        input.trim().chars().collect(),
        input
            .trim()
            .chars()
            .enumerate()
            .fold(FxHashMap::default(), |mut acc, (i, c)| {
                let entry = acc.entry(c);
                match entry {
                    Entry::Vacant(e) => {
                        e.insert(Tunnel::new(i));
                    }
                    Entry::Occupied(mut e) => {
                        e.get_mut().end(i);
                    }
                };
                acc
            }),
    )
}

fn p1(input: &str) -> usize {
    let (input, locations) = parse(input);
    let mut cur = 0;
    let mut total = 0;
    while cur < input.len() {
        let tunnel = locations.get(&input[cur]).unwrap();
        total += tunnel.next(cur).abs_diff(cur);
        cur = tunnel.next(cur) + 1;
    }

    total
}

fn p2(input: &str) -> String {
    let (input, locations) = parse(input);
    let mut cur = 0;
    let mut visited = FxHashSet::default();
    while cur < input.len() {
        visited.insert(input[cur]);
        let tunnel = locations.get(&input[cur]).unwrap();
        cur = tunnel.next(cur) + 1;
    }

    input.iter().filter(|c| visited.insert(**c)).collect()
}

fn p3(input: &str) -> isize {
    let (input, locations) = parse(input);
    let mut cur = 0;
    let mut total = 0;
    while cur < input.len() {
        let tunnel = locations.get(&input[cur]).unwrap();
        if input[cur].is_ascii_uppercase() {
            total -= tunnel.next(cur).abs_diff(cur) as isize;
        } else {
            total += tunnel.next(cur).abs_diff(cur) as isize;
        }
        cur = tunnel.next(cur) + 1;
    }

    total
}

fn main() {
    let now = Instant::now();
    let solution = p1(INPUT);
    println!("p1 {:?} {}", now.elapsed(), solution);

    let now = Instant::now();
    let solution = p2(INPUT);
    println!("p2 {:?} {}", now.elapsed(), solution);

    let now = Instant::now();
    let solution = p3(INPUT);
    println!("p3 {:?} {}", now.elapsed(), solution);
}
