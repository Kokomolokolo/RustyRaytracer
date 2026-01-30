// Refrences used: https://raytracing.github.io/books/RayTracingInOneWeekend.html#overview
//                 https://graphicscodex.com/

// A basic raytracer...

use std::time::Instant;

mod vec3;

fn main() {
    let image_width = 256;
    let image_height = 256;

    // Image rendering
    let start_time = Instant::now();

    println!("P3");
    println!("{} {}", image_height, image_width);
    println!("225");

    for i in 0..image_height {
        for j in 0..image_width {
            eprintln!("Scanlines remaining: {}", image_height - j);
            let r = i as f64 / image_height as f64;
            let g = j as f64 / image_height as f64;
            let b = 0.0;

            let ir = (255.999 * r) as i32;
            let ig = (255.999 * g) as i32;
            let ib = (255.999 * b) as i32;

            println!("{} {} {}", ir, ig, ib);
        }
    }
    let total_time = start_time.elapsed();
    eprintln!("Render complete in {} ms.", total_time.as_millis())
}
