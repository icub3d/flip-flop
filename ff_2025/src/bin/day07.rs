use std::time::Instant;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use cached::proc_macro::cached;

const INPUT: &str = include_str!("inputs/day07.txt");

fn parse(input: &str) -> impl Iterator<Item = (usize, usize)> {
    // TODO did you trim today?
    input.trim().lines().map(|l| {
        l.split_once(' ')
            .map(|(l, r)| (l.parse().unwrap(), r.parse().unwrap()))
            .unwrap()
    })
}

#[cached]
fn dp(r: usize, c: usize, mr: usize, mc: usize) -> usize {
    if r > mr || c > mc {
        return 0;
    } else if r == mr && c == mc {
        return 1;
    }

    dp(r + 1, c, mr, mc) + dp(r, c + 1, mr, mc)
}

fn p1(input: &str) -> usize {
    parse(input).map(|(mr, mc)| dp(0, 0, mr - 1, mc - 1)).sum()
}

#[cached]
fn dp3(r: usize, c: usize, z: usize, mr: usize, mc: usize, mz: usize) -> usize {
    if r > mr || c > mc || z > mz {
        return 0;
    } else if r == mr && c == mc && z == mz {
        return 1;
    }

    dp3(r + 1, c, z, mr, mc, mz) + dp3(r, c + 1, z, mr, mc, mz) + dp3(r, c, z + 1, mr, mc, mz)
}

fn p2(input: &str) -> usize {
    parse(input)
        .map(|(mr, mc)| dp3(0, 0, 0, mr - 1, mc - 1, mr - 1))
        .sum()
}

#[cached(
    key = "u64",
    convert = r#"{
        let mut hasher = DefaultHasher::new();
        values.hash(&mut hasher);
        max.hash(&mut hasher);
        hasher.finish()
    }"#
)]
fn dpn(values: &mut Vec<usize>, max: usize) -> usize {
    if values.iter().any(|v| *v > max) {
        return 0;
    } else if values.iter().all(|v| *v == max) {
        return 1;
    }

    let mut total = 0;
    for i in 0..values.len() {
        values[i] += 1;
        total += dpn(values, max);
        values[i] -= 1;
    }
    total
}

fn p3(input: &str) -> usize {
    parse(input).map(|(md, mv)| dpn(&mut vec![0; md], mv - 1)).sum()
}

fn main() {
    let now = Instant::now();
    let solution = p3("2 2
3 3
2 3
4 3");

    println!("test {:?} {}", now.elapsed(), solution);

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
