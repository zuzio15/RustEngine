
#[derive(Clone)]
pub struct Variable {
    pub value: i32,
    pub max: Option<i32>,
    pub min: Option<i32>,
    //shown on screen
}

impl Variable {
    pub fn new( value: i32, max: Option<i32>, min: Option<i32>) -> Variable {
        Variable{
            value,
            max,
            min
        }
    }

    pub fn set(&mut self, value: i32) {
        self.value = value;
    }

    pub fn add(&mut self, inc: i32) {
        self.value += inc;
        println!("dodalem w variable");

        if let Some(max) = self.max {
            self.value = self.value.min(max);
        }

        if let Some(min) = self.min {
            self.value = self.value.max(min);
        }

    }
}