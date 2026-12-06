

pub struct Interval {
    pub min: f32,
    pub max: f32,
}

impl Interval {
    pub fn size(self) -> f32 {
        self.max - self.min
    }
    pub fn contains(self, num: f32) -> bool {
        self.min <= num && self.max >= num
    }
    pub fn surronds(self, num: f32) -> bool {
        self.min < num && self.max > num
    }
}