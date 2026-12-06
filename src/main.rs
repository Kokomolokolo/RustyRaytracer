// Refrences used: https://raytracing.github.io/books/RayTracingInOneWeekend.html#overview
//                 https://graphicscodex.com/

// A basic raytracer...

use core::f64;
use std::time::Instant;
use vec3::{Color, Vec3, write_color};

use crate::hittable::{HitRecord, Hittable};
use crate::hittable_list::HittableList;
use crate::ray::Ray;
use crate::sphere::Sphere;
use crate::vec3::Point3;

mod ray;
mod vec3;
mod hittable;
mod hittable_list;
mod sphere;
mod interval;

fn main() {
    // Image
    let aspect_ratio = 16.0 / 9.0;
    let image_width = 400;

    // Calculate image height, ensure its at least 1
    let image_height = if (image_width as f32 / aspect_ratio) as i32 > 1 {
        (image_width as f32 / aspect_ratio) as i32
    } else {
        1
    };

    // World
    let mut world = HittableList::new();
    world.add(
        Box::new(Sphere::new(
            Point3::new(0.0, -100.5, -1.0), 
            100.0
        ))
    );
    world.add(
        Box::new(Sphere::new(
            Point3::new(0.0, 0.0, -1.0), 
            0.5
        ))
    );


    // Camera
    let focal_length = 1.0;
    // Calculate viewport values
    let viewport_height = 2.0;
    let viewport_width = viewport_height * (image_width as f64 / image_height as f64);
    let camera_center = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    // Vectors along the horitzontal and vertial viewport edges, Vu and Vv
    let viewport_v = Vec3 {
        x: 0.0,
        y: -viewport_height,
        z: 0.0,
    };
    let viewport_h = Vec3 {
        x: viewport_width,
        y: 0.0,
        z: 0.0,
    };

    // Pixel deltas
    let pixel_delta_h = viewport_h / image_width as f64;
    let pixel_delta_v = viewport_v / image_height as f64;

    // Calculating upper left pixel
    let viewport_upper_left = camera_center
        - Vec3 {
            x: 0.0,
            y: 0.0,
            z: focal_length,
        }
        - viewport_h / 2.0
        - viewport_v / 2.0;
    let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_h + pixel_delta_v);

    // Image rendering
    let start_time = Instant::now();

    println!("P3");
    println!("{} {}", image_width, image_height);
    println!("255");

    for j in 0..image_height {
        eprintln!("Scanlines remaining: {}", image_height - j);
        for i in 0..image_width {
            let pixel_center =
                pixel00_loc + (i as f64 * pixel_delta_h) + (j as f64 * pixel_delta_v);

            let ray_dir = pixel_center - camera_center;

            let r = Ray::new(camera_center, ray_dir);

            let color = ray_color(&r, &world);
            write_color(&color);
        }
    }
    let total_time = start_time.elapsed();
    eprintln!("Render complete in {} ms.", total_time.as_millis())
}

fn ray_color(r: &Ray, world: &dyn Hittable) -> Color {
    let mut rec = HitRecord {
        p: Point3::new(0.0, 0.0, 0.0),
        normal: Point3::new(0.0, 0.0, 0.0),
        t: 0.0,
        front_face: false,
    };
    
    if world.hit(r, 0.001, f64::INFINITY, &mut rec) {
        eprintln!("{:?}", rec.normal);
        return 0.5 * (rec.normal + Color::new(1.0, 1.0, 1.0));
    }

    let unit_direction = r.direction().normalize();
    let a = 0.5*(unit_direction.y +1.0);
    Color::new(1.0, 1.0, 1.0) * (1.0 - a) + Color::new(0.5, 0.7, 1.0) * a
}

fn hit_shere(center: &Point3, radius: f64, ray: &Ray) -> f64 {
    let oc = *center - *ray.origin();
    let a = ray.direction().length_squared();
    let h = ray.direction().dot(&oc);
    let c = oc.dot(&oc) - radius * radius;
    let discriminant = h*h - a*c;

    if discriminant < 0.0 {
        return  -1.0;
    } else {
        return (h - discriminant.sqrt()) / a;
    }
}