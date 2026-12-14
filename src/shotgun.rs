pub struct Shell {
    pub id: u32,
    pub is_blank: bool,
}

pub struct Shotgun {
    pub shells: Vec<Shell>, // will be treated as queue
}

impl Shotgun {
    pub fn new() -> Self {
        Self {
            shells: Vec::new(),
        }
    }
}