
use crate::{hittable::Hittable, ray::Ray};

pub struct HittableList {
    pub objects: Vec<Box<dyn Hittable>>, // Da nicht bekannt ist wie groß das Objekt ist, wird es via Box auf dem Heap gespeichert.
}                                        // dyn auch wegen der unbekannten größe, aber sicher implementiert das Objekt hittable.