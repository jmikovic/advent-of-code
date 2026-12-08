use std::fs;
use std::io::{self, BufRead};
use std::collections::HashMap;
use std::path::Path;


fn main() {
    day1();
}

fn day1() {
    let mut id_counter:HashMap<i32, i32>  = HashMap::new();

    if let Ok(lines) = read_lines("./day1_input.txt") {
        for line in lines.map_while(Result::ok) {
            let val: i32 = line.parse().unwrap();
            if let Some(count) = id_counter.get(&val) {
                id_counter.insert(val, count + 1);
            } else {
                id_counter.insert(val, 1);
            };
        }
    }

    let mut v: Vec<_> = id_counter.iter().into_iter().collect();
    v.sort_by(|x, y| y.1.cmp(&x.1));

    let result_part_1: i32 = v[0].0 * v[1].0 * v[2].0;
    let mut result_part_2: i32 = 1;
    for el in v.last_chunk::<3>().as_slice()[0] {
        result_part_2 *= el.0;
    }
    println!("PART1: {}", result_part_1);
    println!("PART2: {}", result_part_2)
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<fs::File>>>
where P: AsRef<Path>, {
    let file = fs::File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
