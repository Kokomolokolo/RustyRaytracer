

use crate::vec3::{Vec3, Point3};

pub struct Ray {
    origin: Point3,
    direction: Vec3,
}

impl Ray {
    pub fn new(origin: Point3, direction: Vec3) -> Self {
        Ray { origin, direction }
    }
    
    // Getters for origin und direction
    pub fn origin(&self) -> &Point3 {
        &self.origin
    }
    pub fn direction(&self) -> &Vec3 {
        &self.direction
    }

    // at um Punkt auf dem Ray zu brechnen
    fn at(&self, t: f64) -> Point3 {
        self.origin + self.direction * t
    }
}
