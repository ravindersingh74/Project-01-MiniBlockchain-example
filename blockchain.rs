use chrono::Utc;
use crate::block::Block;

#[derive(Debug)]

pub struct Blockchain{
    pub chain:Vec<Block>,
    pub difficulty:usize,

}

impl Blockchain{
    pub fn new (difficulty:usize)->Self{
        let genesis=Block::new(
            0,
            Utc::now().timestamp(),
            "Genesis Block".to_string(),
            "0".to_string(),
        );

Blockchain{
    chain:vec![genesis],
    difficulty,
}

    }

pub fn latest_block(&self)->&Block{
    self.chain.last().unwrap()

}

pub fn add_block(&mut self,data:String){
    let prev=self.latest_block();

    let mut block=Block::new(
        self.chain.len()as u64,
        Utc::now().timestamp(),
        data,
        prev.hash.clone(),
    );

    block.mine(self.difficulty);
    self.chain.push(block);

}

pub fn is_valid(&self)->bool{
    for i in 1..self.chain.len(){
        let current=&self.chain[i];
        let previous=&self.chain[i-1];

        if current.hash !=current.calculate_hash(){
            return false;
        }
if current.prev_hash !=previous.hash{
    return false;
}

    }
    true
}


}


#[cfg(test)]
mod tests{
    use super::*;

    #[test]

    fn blockchian_valid(){
        let mut bc = Blockchain::new(2);
        bc.add_block("Block 1".into());
        bc.add_block("Block 2".into());

        assert!(bc.is_valid())
    }

#[test]

fn blockchain_tampered(){
    let mut bc = Blockchain::new(2);
    bc.add_block("Block 1".into());

    bc.chain[1].data="Hacked".into();
    assert!(!bc.is_valid());
}

}