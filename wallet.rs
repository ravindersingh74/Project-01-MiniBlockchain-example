use sha2::{Sha256,Digest};

#[derive(Debug)]

pub struct Wallet{
    pub address : String,
}

impl Wallet{
    pub fn new(name:&str)->Self{
        let mut hasher=Sha256::new();
        hasher.update(name.as_bytes());
        let address=format!("{:x}",hasher.finalize());

        Wallet{address}
    }
}