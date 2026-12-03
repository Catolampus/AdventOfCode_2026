use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("inp.txt")?;
    let reader = BufReader::new(file);
    let mut total: HashMap<i32, i32> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let numb: i32 = line.trim().parse().expect("Not num");
        total
            .entry(numb)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }
    // println!("{:?}", total);
    let mut total: Vec<_> = total.into_iter().collect();
    // println!("{:?}", total);
    total.sort_by(|a, b| {
        let a_v = a.1;
        let b_v = b.1;
        b_v.cmp(&a_v)
    });
    //println!("{:?}", total);
    let mut res: i32 = 1;
    for (key, _) in total.iter().skip(total.len() - 3) {
        res *= key;
    }
    println!("{res}");
    Ok(())
}
