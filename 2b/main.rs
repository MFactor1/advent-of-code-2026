use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::io;
use std::io::Read;

const fn ascii_lut() -> [u8; 122] {
    let mut table = [255u8; 122];
    table[114] = 1; // r
    table[111] = 2; // o
    table[121] = 3; // y
    table[103] = 4; // g
    table[98] = 5;  // b
    table[118] = 6; // v
    table
}

const fn order_lut() -> [u8; 122] {
    let mut table = [255u8; 122];
    table[114] = 1; // r
    table[111] = 6; // o
    table[121] = 5; // y
    table[103] = 4; // g
    table[98] = 3;  // b
    table[118] = 2; // v
    table
}

const TABLE: [u8; 122] = ascii_lut();
const ORDER: [u8; 122] = order_lut();

fn main() -> Result<(), Box<dyn Error>> {
    let fd = fs::File::open("input.txt")?;
    let mut reader = io::BufReader::new(fd);
    let mut ins = vec![114];
    let _ = reader.read_to_end(&mut ins)?;
    let mut moves: HashMap<u8, u32> = HashMap::new();
    let _ = ins.pop();

    for i in ins {
        moves.entry(i)
            .and_modify(|c| { *c += 1 })
            .or_insert(1);
    }

    let mut dist = 0;
    for v in moves.values() {
        dist += 6 * (v - 1);
    }

    let mut keys = moves.keys().copied().collect::<Vec<u8>>();
    keys.dedup();
    keys.sort_by_key(|k| ORDER[*k as usize]);

    for i in 1..keys.len() {
        let prev = TABLE[keys[i - 1] as usize];
        let next = TABLE[keys[i] as usize];

        if next > prev {
            dist += (next - prev) as u32;
        } else {
            dist += (next + 6 - prev) as u32;
        }
    }

    println!("Traveled: {}", dist);
    Ok(())
}
