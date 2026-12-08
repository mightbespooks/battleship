pub struct Ship {
    name: String,
    size: u32,
    hits: u32
}

impl Ship {
    pub fn new(name: &str, size: u32) -> Self {
        Self {
            name: String::from(name), 
            size,
            hits: 0
        }
    }

    pub fn sunk(&self) -> bool {
        self.hits >= self.size
    }
}