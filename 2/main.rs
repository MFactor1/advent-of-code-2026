use std::error::Error;
use std::fs;
use std::io;
use std::io::Read;

const fn ascii_lut() -> [u8; 122] {
    let mut table = [255u8; 122];
    table[114] = 1;
    table[111] = 2;
    table[121] = 3;
    table[103] = 4;
    table[98] = 5;
    table[118] = 6;
    table
}

const TABLE: [u8; 122] = ascii_lut();

fn main() -> Result<(), Box<dyn Error>> {
    let fd = fs::File::open("input.txt")?;
    let mut reader = io::BufReader::new(fd);
    let mut ins = vec![114];
    let _ = reader.read_to_end(&mut ins)?;

    let mut dist: u32 = 0;
    for i in 1..(ins.len() - 1) {
        let prev = TABLE[ins[i - 1] as usize];
        let next = TABLE[ins[i] as usize];

        if next > prev {
            dist += (next - prev) as u32;
        } else {
            dist += (next + 6 - prev) as u32;
        }
    }

    println!("Traveled: {}", dist);
    Ok(())
}
