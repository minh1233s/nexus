// Nexus Config Types - Reconstructed from binary analysis


use serde::{Deserialize, Serialize};
use std::ops::{Add, Sub, Mul, Div};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn zero() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0 }
    }

    pub fn one() -> Self {
        Self { x: 1.0, y: 1.0, z: 1.0 }
    }

    pub fn magnitude(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn normalized(&self) -> Self {
        let mag = self.magnitude();
        if mag > 0.0 {
            *self / mag
        } else {
            *self
        }
    }

    pub fn dot(&self, other: &Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(&self, other: &Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    pub fn distance(&self, other: &Self) -> f32 {
        (*self - *other).magnitude()
    }
}

impl Add for Vector3 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self { x: self.x + other.x, y: self.y + other.y, z: self.z + other.z }
    }
}

impl Sub for Vector3 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self { x: self.x - other.x, y: self.y - other.y, z: self.z - other.z }
    }
}

impl Mul<f32> for Vector3 {
    type Output = Self;
    fn mul(self, scalar: f32) -> Self {
        Self { x: self.x * scalar, y: self.y * scalar, z: self.z * scalar }
    }
}

impl Div<f32> for Vector3 {
    type Output = Self;
    fn div(self, scalar: f32) -> Self {
        Self { x: self.x / scalar, y: self.y / scalar, z: self.z / scalar }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq)]
pub struct Color3 {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Color3 {
    pub fn new(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }

    pub fn white() -> Self { Self { r: 1.0, g: 1.0, b: 1.0 } }
    pub fn black() -> Self { Self { r: 0.0, g: 0.0, b: 0.0 } }
    pub fn red() -> Self { Self { r: 1.0, g: 0.0, b: 0.0 } }
    pub fn green() -> Self { Self { r: 0.0, g: 1.0, b: 0.0 } }
    pub fn blue() -> Self { Self { r: 0.0, g: 0.0, b: 1.0 } }
    pub fn yellow() -> Self { Self { r: 1.0, g: 1.0, b: 0.0 } }
    pub fn cyan() -> Self { Self { r: 0.0, g: 1.0, b: 1.0 } }
    pub fn magenta() -> Self { Self { r: 1.0, g: 0.0, b: 1.0 } }

    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
        }
    }

    pub fn to_rgb(&self) -> (u8, u8, u8) {
        (
            (self.r.clamp(0.0, 1.0) * 255.0) as u8,
            (self.g.clamp(0.0, 1.0) * 255.0) as u8,
            (self.b.clamp(0.0, 1.0) * 255.0) as u8,
        )
    }

    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        Self {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq)]
pub struct Color4 {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color4 {
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_color3(c: Color3, a: f32) -> Self {
        Self { r: c.r, g: c.g, b: c.b, a }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq)]
pub struct UDim2 {
    pub x_scale: f32,
    pub x_offset: f32,
    pub y_scale: f32,
    pub y_offset: f32,
}

impl UDim2 {
    pub fn new(x_scale: f32, x_offset: f32, y_scale: f32, y_offset: f32) -> Self {
        Self { x_scale, x_offset, y_scale, y_offset }
    }

    pub fn from_scale(x: f32, y: f32) -> Self {
        Self { x_scale: x, x_offset: 0.0, y_scale: y, y_offset: 0.0 }
    }

    pub fn from_offset(x: f32, y: f32) -> Self {
        Self { x_scale: 0.0, x_offset: x, y_scale: 0.0, y_offset: y }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq)]
pub struct CFrame {
    pub position: Vector3,
    pub rotation: [f32; 9], // 3x3 rotation matrix
}

impl CFrame {
    pub fn new(pos: Vector3) -> Self {
        Self {
            position: pos,
            rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        }
    }

    pub fn look_at(from: Vector3, to: Vector3, up: Vector3) -> Self {
        let forward = (to - from).normalized();
        let right = up.cross(&forward).normalized();
        let new_up = forward.cross(&right);

        Self {
            position: from,
            rotation: [
                right.x, right.y, right.z,
                new_up.x, new_up.y, new_up.z,
                -forward.x, -forward.y, -forward.z,
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq)]
pub struct Ray {
    pub origin: Vector3,
    pub direction: Vector3,
}

impl Ray {
    pub fn new(origin: Vector3, direction: Vector3) -> Self {
        Self { origin, direction: direction.normalized() }
    }

    pub fn point_at(&self, t: f32) -> Vector3 {
        self.origin + self.direction * t
    }
}