use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::commons;

#[derive(Clone, Copy, Debug)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

// Color and Point used for diffrent opperations, but also a Vec3
pub type Color = Vec3;
pub type Point3 = Vec3;

pub fn write_color(pixel_color: &Color, samples_per_pixel: i32) {
    let mut r = pixel_color.x;
    let mut g = pixel_color.y;
    let mut b = pixel_color.z;

    let scale = 1.0 / samples_per_pixel as f64;
    // Gamma correctionn
    r = f64::sqrt(r * scale);
    g = f64::sqrt(g * scale);
    b = f64::sqrt(b * scale);

    println!("{} {} {}", 
        (256.0 * r.clamp(0.0, 0.999)) as i32, 
        (256.0 * g.clamp(0.0, 0.999)) as i32, 
        (256.0 * b.clamp(0.0, 0.999)) as i32
    )
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Vec3 { x, y, z }
    }

    pub fn all(num: f64) -> Self {
        Vec3 { x: num, y: num, z: num }
    }

    pub fn random() -> Self {
        Vec3::new(
            commons::random_double(), 
            commons::random_double(), 
            commons::random_double()
        )
    }
    pub fn random_range(min: f64, max: f64) -> Self {
        Vec3::new(
            commons::random_double_range(min, max), 
            commons::random_double_range(min, max), 
            commons::random_double_range(min, max), 
        )
    }

    pub fn length(&self) -> f64 {
        self.length_squared().sqrt()
    }

    pub fn length_squared(&self) -> f64 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    // Sum of corresponding components
    pub fn dot(&self, e: &Vec3) -> f64 {
        self.x * e.x + self.y * e.y + self.z * e.z
    }

    pub fn normalize(&self) -> Self {
        let length = self.length();
        *self / length
    }
    // TODO: will ich erst noch verstehen, brauche ich auch erst später
    // pub fn cross(self)
}

pub fn random_in_unit_sphere() -> Vec3 {
    loop {
        let p = Vec3::random_range(-1.0, 1.0);
        if p.length_squared() >= 1.0 {
            continue;
        }
        return p;
    }
}
pub fn random_unit_vector() -> Vec3 {
    random_in_unit_sphere().normalize()
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, other: Vec3) -> Vec3 {
        Vec3 {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }
}
impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, other: Vec3) -> Vec3 {
        Vec3 {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
}

impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3 {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

// Dividieren durch f64
impl Div<f64> for Vec3 {
    type Output = Vec3;
    fn div(self, t: f64) -> Vec3 {
        Vec3 {
            x: self.x / t,
            y: self.y / t,
            z: self.z / t,
        }
    }
}
// Multiplizieren mit f64
impl Mul<f64> for Vec3 {
    type Output = Vec3;
    fn mul(self, t: f64) -> Vec3 {
        Vec3 {
            x: self.x * t,
            y: self.y * t,
            z: self.z * t,
        }
    }
}

impl Mul<Vec3> for f64 {
    type Output = Vec3;
    fn mul(self, v: Vec3) -> Vec3 {
        Vec3 {
            x: self * v.x,
            y: self * v.y,
            z: self * v.z,
        }
    }
}
