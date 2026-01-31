// Refrences used: https://raytracing.github.io/books/RayTracingInOneWeekend.html#overview
//                 https://graphicscodex.com/

// A basic raytracer...

use std::time::Instant;
use vec3::{Color, Vec3, write_color};

mod vec3;
mod ray;

fn main() {
    let aspect_ratio = 16.0 / 9.0;
    let image_width = 400;

    // Calculate image height, ensure its at least 1
    let image_height = if (image_width as f32 / aspect_ratio) as i32 > 1 {
        (image_width as f32 / aspect_ratio) as i32
    } else {
        1
    };
    // Calculate viewport values
    let viewport_height = 2.0;
    let viewport_width = viewport_height * (image_width as f64 / image_height as f64);

    // Image rendering
    let start_time = Instant::now();

    println!("P3");
    println!("{} {}", image_height, image_width);
    println!("225");

    for i in 0..image_height {
        eprintln!("Scanlines remaining: {}", image_height - i);
        for j in 0..image_width {
            let pixel_color = Color {
                x: i as f64 / (image_width - 1) as f64,
                y: j as f64 / (image_width - 1) as f64,
                z: 0.0,
            };
            write_color(&pixel_color);
        }
    }
    let total_time = start_time.elapsed();
    eprintln!("Render complete in {} ms.", total_time.as_millis())
}
