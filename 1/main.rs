use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::io;
use std::io::BufRead;

fn main() -> Result<(), Box<dyn Error>> {
    let fd = fs::File::open("input.txt")?;
    let reader = io::BufReader::new(fd);
    let mut ids: HashMap<usize, usize> = HashMap::new();

    for line in reader.lines() {
        ids.entry(line?.parse()?)
            .and_modify(|c| { *c += 1 })
            .or_insert(1);
    }

    let first = *ids.iter().max_by_key(|kv| kv.1).unwrap().0;
    ids.remove(&first);
    let second = *ids.iter().max_by_key(|kv| kv.1).unwrap().0;
    ids.remove(&second);
    let third = *ids.iter().max_by_key(|kv| kv.1).unwrap().0;

    println!("Most frequent: {} * {} * {} = {}", first, second, third, first * second * third);

    let firstl = *ids.iter().min_by_key(|kv| kv.1).unwrap().0;
    ids.remove(&firstl);
    let secondl = *ids.iter().min_by_key(|kv| kv.1).unwrap().0;
    ids.remove(&secondl);
    let thirdl = *ids.iter().min_by_key(|kv| kv.1).unwrap().0;

    println!("Least frequent: {} * {} * {} = {}", firstl, secondl, thirdl, firstl * secondl * thirdl);
    Ok(())
}
