use crate::{ray::Ray, vec3::{Point3, Vec3}};


#[derive(Clone)]
pub struct Camera {
    pub image_width: i32,
    pub image_height: i32,
    pub center: Vec3,
    pub pixel00_loc: Vec3,
    pub pixel_delta_h: Vec3,
    pub pixel_delta_v: Vec3,
}

impl Camera {
    pub fn new(image_width: i32) -> Self {
        // Image
        let aspect_ratio = 16.0 / 9.0;
    
        // Calculate image height, ensure its at least 1
        let image_height = if (image_width as f32 / aspect_ratio) as i32 > 1 {
            (image_width as f32 / aspect_ratio) as i32
        } else {
            1
        };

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

        Self { image_width, image_height, center: camera_center, pixel00_loc, pixel_delta_h, pixel_delta_v }
    }

    pub fn get_ray(&self, i: i32, j: i32) -> Ray {
        let offset_x = rand::random::<f64>();
        let offset_y = rand::random::<f64>();

        let pixel_sample =
            self.pixel00_loc
            + (i as f64 + offset_x) * self.pixel_delta_h
            + (j as f64 + offset_y) * self.pixel_delta_v;

        let ray_dir = pixel_sample - self.center;

        Ray::new(self.center, ray_dir)
    }
}