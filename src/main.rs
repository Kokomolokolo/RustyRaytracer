// Refrences used: https://raytracing.github.io/books/RayTracingInOneWeekend.html#overview
//                 https://graphicscodex.com/

// A basic raytracer...

use core::f64;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use vec3::{Color, Vec3, write_color};

use macroquad::prelude::*;

use crate::camera::Camera;
use crate::hittable_list::HittableList;
use crate::ray::Ray;
use crate::render::{Buffer, render};
use crate::sphere::Sphere;
use crate::vec3::Point3;

mod ray;
mod vec3;
mod hittable;
mod hittable_list;
mod sphere;
mod interval;
mod camera;
mod render;
mod commons;

pub const SAMPLES_PER_PIXEL: i32 = 100;
pub const MAX_DEPTH: i32 = 50;

fn main() {
    let mut args = std::env::args();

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
    let camera = Camera::new(800);

    // Buffer in den alle Daten geschrieben werden
    let buffer = Arc::new(Mutex::new(vec![
        Color::new(0.0, 0.0, 0.0);
        (camera.image_width * camera.image_height) as usize
    ]));
    let cam = camera.clone();

    if args.any(|a| a == "window") {
        macroquad::Window::new(
            "Raytracer",
            window_loop(buffer, cam.image_width as usize, cam.image_height as usize, cam, world)
        ); 
    } else {
        let buff = buffer.clone();
        // Das Bild auf einem eigenen Thread rendern
        let worker = std::thread::spawn(move || {
            let start_time = Instant::now();
            render(&camera, &world, buffer);
            eprintln!("Render complete in {} ms.", start_time.elapsed().as_millis())
        });
        // Join wartet bis der thread fertig ist
        worker.join().unwrap();
        println!("P3");
        println!("{} {}", cam.image_width, cam.image_height);
        println!("255");
    
        let pixels = buff.lock().unwrap();
    
        for color in pixels.iter() {
            write_color(color, SAMPLES_PER_PIXEL);
        }
    }

}

pub async fn window_loop(
    buffer: Buffer, width: usize, height: usize,
    camera: Camera,
    world: HittableList,
) {
    let mut image = Image::gen_image_color(width as u16, height as u16, BLACK);
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);

    let buff = buffer.clone();

    // Das Bild auf einem eigenen Thread rendern
    let worker = std::thread::spawn(move || {
        let start_time = Instant::now();
        render(&camera, &world, buffer);
        eprintln!("Render complete in {} ms.", start_time.elapsed().as_millis())
    });

    let mut frame_since_update = 0;
    loop {
        // Buffer lesen und in bytes umrechnen
        {
            frame_since_update = 0;
            
            let pixels = {
                let pixels = buff.lock().unwrap();
                pixels.clone()
            };
            for (idx, color) in pixels.iter().enumerate() {
                // Da ein Pixel aus 4 bytes besteht
                let start = idx * 4;
                let scale = 1.0 / SAMPLES_PER_PIXEL as f64;
                image.bytes[start] = (color.x * scale * 256.0) as u8;
                image.bytes[start + 1] = (color.y * scale * 256.0) as u8;
                image.bytes[start + 2] = (color.z * scale * 256.0) as u8;
                image.bytes[start + 3] = 255;
            }
        }
        texture.update(&image);

        clear_background(BLACK);

        let aspect_ratio = width as f32 / height as f32;
        
        let mut draw_width = screen_width();
        let mut draw_height = draw_width / aspect_ratio;
        
        if draw_height > screen_height() {
            draw_height = screen_height();
            draw_width = draw_height * aspect_ratio;
        }
        
        let x = (screen_width() - draw_width) / 2.0;
        let y = (screen_height() - draw_height) / 2.0;


        draw_texture_ex(&texture, x, y, WHITE, 
            DrawTextureParams {
                dest_size: Some(vec2(draw_width, draw_height)),
                ..Default::default()
            });
        frame_since_update += 1;
        next_frame().await;
    }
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