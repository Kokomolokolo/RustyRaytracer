use std::sync::{Arc, Mutex};

use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::{MAX_DEPTH, SAMPLES_PER_PIXEL, camera::Camera, hittable::{HitRecord, Hittable}, hittable_list::HittableList, ray::Ray, vec3::{self, Color, Point3}};

pub type Buffer = Arc<Mutex<Vec<Color>>>;

pub fn render(cam: &Camera, world: &HittableList, buffer: Buffer) {
    (0..cam.image_height).into_par_iter().for_each(|j| {
        let mut row = Vec::with_capacity(cam.image_width as usize);
        for i in 0..cam.image_width {
            let mut pixel_color = Color::new(0.0, 0.0, 0.0);
            for _ in 0..SAMPLES_PER_PIXEL {
                let r = cam.get_ray(i, j);
    
                pixel_color = ray_color(&r, world, MAX_DEPTH) + pixel_color;
            }

            row.push(pixel_color);
        }
        let mut pixels = buffer.lock().unwrap();
        let start = (j * cam.image_width) as usize;
        let end = start + cam.image_width as usize;
        pixels[start..end].copy_from_slice(&row);
    });
}


fn ray_color(r: &Ray, world: &dyn Hittable, depth: i32) -> Color {
    if depth <= 0 {
        return Color::new(0.0, 0.0, 0.0);
    }
    
    let mut rec = HitRecord {
        p: Point3::new(0.0, 0.0, 0.0),
        normal: Point3::new(0.0, 0.0, 0.0),
        t: 0.0,
        front_face: false,
    };
    
    if world.hit(r, 0.001, f64::INFINITY, &mut rec) {
        let direction = rec.normal + vec3::random_unit_vector();
        return 0.5 * ray_color(&Ray::new(rec.p, direction), world, depth - 1);
    }

    let unit_direction = r.direction().normalize();
    let a = 0.5*(unit_direction.y +1.0);
    Color::new(1.0, 1.0, 1.0) * (1.0 - a) + Color::new(0.5, 0.7, 1.0) * a
}