mod block;
mod blockchain;
mod wallet;
mod storage;

use crate::blockchain::Blockchain;
use crate:: wallet::Wallet;
use storage::{save_chain, load_chain};
fn main() {
    let mut blockchain = match load_chain() {
        Ok(chain) => Blockchain { chain, difficulty: 3 },
        Err(_) => Blockchain::new(3),
    };

    let wallet = Wallet::new("Akash");
    println!("Wallet Address: {}", wallet.address);

    blockchain.add_block("First transaction".into());
    blockchain.add_block("Second transaction".into());

    println!("Blockchain valid: {}", blockchain.is_valid());

    // 🔴 Tamper demo
    blockchain.chain[1].data = "Hacked transaction".into();
    println!("After tampering valid: {}", blockchain.is_valid());

    save_chain(&blockchain.chain).unwrap();
    println!("Blockchain saved to chain.json");

    for block in &blockchain.chain {
        println!("{:#?}", block);
    }
}
