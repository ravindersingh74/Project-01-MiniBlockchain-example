use std::fs;
use std::io;
use crate::block::Block;

pub fn save_chain(chain: &Vec<Block>) -> io::Result<()> {
    let json = serde_json::to_string_pretty(chain).unwrap();
    fs::write("chain.json", json)
}


pub fn load_chain() -> io::Result<Vec<Block>> {
    let data = fs::read_to_string("chain.json")?;
    let chain: Vec<Block> = serde_json::from_str(&data).unwrap();
    Ok(chain)
}
