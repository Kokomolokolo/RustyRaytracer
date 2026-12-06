use crate::vec3::Point3;
use crate::ray::Ray;
use crate::hittable::{HitRecord, Hittable};

pub struct Sphere {
    center: Point3,
    radius: f64,
}

impl Sphere {
    pub fn new(center: Point3, radius: f64) -> Self {
        Self { 
            center, 
            radius 
        }
    }

}
impl Hittable for Sphere {
    fn hit(&self, r: &Ray, ray_tmin: f64, ray_tmax: f64, rec: &mut HitRecord) -> bool {
        let oc = self.center - *r.origin(); // dereferencing here should be done
        let a = r.direction().length_squared();
        let h = r.direction().dot(&oc); 
        let c = oc.dot(&oc) - self.radius * self.radius;
        let discriminant = h*h - a*c;
    
        if discriminant < 0.0 {
            return false;
        }
    
        let sqrtd = discriminant.sqrt();
    
        // As the sqrt has 2 Solutions (h+sqrd) and (h-sqrd) both are tried to find the closer one.
        let mut root = (h-sqrtd) / a;
        if root <= ray_tmin || root >= ray_tmax {
            root = (h+sqrtd) / a;
            if root <= ray_tmin || root >= ray_tmax {
                return false; // Both not in accapatble range or just not there, so not hit
            }
        }
        rec.t = root;
        rec.p = r.at(rec.t);

        let outward_normal = (rec.p - self.center) / self.radius;
        rec.set_face_normal(r, &outward_normal);
        // rec.normal = (rec.p - self.center) / self.radius;

        true
    }
}