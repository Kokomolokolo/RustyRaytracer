// Objects in the world, not called object cause of oop
// --------************---------

use crate::{ray::Ray, vec3::{Point3, Vec3}};
pub struct HitRecord {
    pub p: Point3, // Point where the ray hits
    pub normal: Vec3, // Normal vec of the point on the hittable
    pub t: f64, // t at the point of hitting
}

// Every "thing" in the world will inheirit the Hittable trait and will have a hit method.
pub trait Hittable {
    fn hit(&self, r: &Ray, ray_tmin: f64, ray_tmax: f64, rec: &mut HitRecord) -> bool;
}

