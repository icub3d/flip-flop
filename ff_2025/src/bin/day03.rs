use std::time::Instant;

use rustc_hash::FxHashMap;

const INPUT: &str = include_str!("inputs/day03.txt");

fn parse(input: &str) -> impl Iterator<Item = (usize, usize, usize)> {
    // TODO did you trim today?
    input.trim().lines().map(|l| {
        let mut pp = l.split(',').map(|p| p.parse::<usize>().unwrap());
        (pp.next().unwrap(), pp.next().unwrap(), pp.next().unwrap())
    })
}

fn p1(input: &str) -> String {
    let counts: FxHashMap<(usize, usize, usize), usize> =
        parse(input).fold(FxHashMap::default(), |mut acc, bush| {
            *acc.entry(bush).or_default() += 1;
            acc
        });
    let max = counts
        .iter()
        .max_by_key(|(_, v)| *v)
        .map(|(k, _)| k)
        .unwrap();
    format!("{},{},{}", max.0, max.1, max.2)
}

fn p2(input: &str) -> usize {
    parse(input)
        .filter(|(r, g, b)| r != g && r != b && g != b && g > r && g > b)
        .count()
}

fn p3(input: &str) -> usize {
    parse(input)
        .map(|(r, g, b)| {
            if r == g || g == b || r == b {
                10
            } else if r > g && r > b {
                5
            } else if g > r && g > b {
                2
            } else {
                4
            }
        })
        .sum()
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
