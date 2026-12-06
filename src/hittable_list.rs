
use crate::{hittable::{HitRecord, Hittable}, ray::Ray, vec3::{self, Point3, Vec3}};

pub struct HittableList {
    pub objects: Vec<Box<dyn Hittable + Send + Sync>>, // Da nicht bekannt ist wie groß das Objekt ist, wird es via Box auf dem Heap gespeichert.
}                                        // dyn auch wegen der unbekannten größe, aber sicher implementiert das Objekt hittable.

impl HittableList {
    pub fn new() -> Self {
        Self { objects: Vec::new() }
    }
    pub fn clear(&mut self) {
        self.objects.clear();
    }
    pub fn add(&mut self, object: Box<dyn Hittable + Send + Sync>) {
        self.objects.push(object);
    }
}

impl Hittable for HittableList {
    fn hit(&self, r: &Ray, ray_tmin: f64, ray_tmax: f64, rec: &mut HitRecord) -> bool {
        let mut temp_rec = HitRecord {
            p: Point3::new(0.0, 0.0, 0.0), // Default Werte, werden überschrieben
            normal: Point3::new(0.0, 0.0, 0.0),
            t: 0.0,
            front_face: false,
        };
        
        let mut hit_anything = false;
        let mut closest_so_far = ray_tmax; // das nächste Ziel liegt in der unendlichkeit

        for object in &self.objects {
            if object.hit(r, ray_tmin, closest_so_far, &mut temp_rec) {
                closest_so_far = temp_rec.t;
                hit_anything = true;
                *rec = temp_rec
            }
        }
        hit_anything
    }
}