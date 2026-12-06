// Objects in the world, not called object cause of oop
// --------************---------

use crate::{ray::Ray, vec3::{Point3, Vec3}};

#[derive(Clone, Copy)]
pub struct HitRecord {
    pub p: Point3, // Point where the ray hits
    pub normal: Vec3, // Normal vec of the point on the hittable
    pub t: f64, // t at the point of hitting
    pub front_face: bool, // Is the ray hitting from the outside, or inside? Important for materials like glass
}

// Every "thing" in the world will inheirit the Hittable trait and will have a hit method.
pub trait Hittable {
    fn hit(&self, r: &Ray, ray_tmin: f64, ray_tmax: f64, rec: &mut HitRecord) -> bool;
}

impl HitRecord {
    pub fn set_face_normal(&mut self, r: &Ray, outward_normal: &Vec3) {
        // Sets the hit record normal
        // outward_normal is assumed to be normalized

        // if the dot product of 2 vectorts is neg, they are pointing towards eachother
        // so in this case, its a front face
        self.front_face = r.direction().dot(outward_normal) < 0.0;

        self.normal = if self.front_face {
            *outward_normal
        } else {
            -*outward_normal
        }
    }
}