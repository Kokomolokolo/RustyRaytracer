use std::sync::{Arc, Mutex};

use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::{SAMPLES_PER_PIXEL, camera::Camera, hittable::{HitRecord, Hittable}, hittable_list::HittableList, ray::Ray, vec3::{Color, Point3}};

pub type Buffer = Arc<Mutex<Vec<Color>>>;

pub fn render(cam: &Camera, world: &HittableList, buffer: Buffer) {
    (0..cam.image_height).into_par_iter().for_each(|j| {
        let mut row = Vec::with_capacity(cam.image_width as usize);
        for i in 0..cam.image_width {
            let mut pixel_color = Color::new(0.0, 0.0, 0.0);
            for _ in 0..SAMPLES_PER_PIXEL {
                let r = cam.get_ray(i, j);
    
                pixel_color = ray_color(&r, world) + pixel_color;
            }

            row.push(pixel_color);
        }
        let mut pixels = buffer.lock().unwrap();
        let start = (j * cam.image_width) as usize;
        let end = start + cam.image_width as usize;
        pixels[start..end].copy_from_slice(&row);
    });
}


fn ray_color(r: &Ray, world: &dyn Hittable) -> Color {
    let mut rec = HitRecord {
        p: Point3::new(0.0, 0.0, 0.0),
        normal: Point3::new(0.0, 0.0, 0.0),
        t: 0.0,
        front_face: false,
    };
    
    if world.hit(r, 0.001, f64::INFINITY, &mut rec) {
        //eprintln!("{:?}", rec.normal);
        return 0.5 * (rec.normal + Color::new(1.0, 1.0, 1.0));
    }

    let unit_direction = r.direction().normalize();
    let a = 0.5*(unit_direction.y +1.0);
    Color::new(1.0, 1.0, 1.0) * (1.0 - a) + Color::new(0.5, 0.7, 1.0) * a
}