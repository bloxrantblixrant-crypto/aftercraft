//! Aftercraft core: project model, keyframes, interpolation.
use serde::{Deserialize, Serialize};

pub trait Lerp: Copy {
    fn lerp(a: Self, b: Self, t: f32) -> Self;
}
impl Lerp for f32 {
    fn lerp(a: f32, b: f32, t: f32) -> f32 {
        a + (b - a) * t
    }
}
impl Lerp for [f32; 2] {
    fn lerp(a: Self, b: Self, t: f32) -> Self {
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Key<T> {
    pub time: f64,
    pub value: T,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prop<T> {
    pub value: T,
    #[serde(default)]
    pub keys: Vec<Key<T>>,
}

impl<T: Lerp> Prop<T> {
    pub fn new(value: T) -> Self {
        Self { value, keys: vec![] }
    }

    /// Linear interpolation between keyframes (bezier easing comes later).
    pub fn at(&self, t: f64) -> T {
        let k = &self.keys;
        if k.is_empty() {
            return self.value;
        }
        if t <= k[0].time {
            return k[0].value;
        }
        if t >= k[k.len() - 1].time {
            return k[k.len() - 1].value;
        }
        for w in k.windows(2) {
            if t >= w[0].time && t <= w[1].time {
                let span = (w[1].time - w[0].time).max(1e-9);
                let f = ((t - w[0].time) / span) as f32;
                return T::lerp(w[0].value, w[1].value, f);
            }
        }
        self.value
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layer {
    pub name: String,
    pub color: [f32; 3],
    pub size: [f32; 2],
    pub position: Prop<[f32; 2]>,
    pub opacity: Prop<f32>,
    pub in_point: f64,
    pub out_point: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comp {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub duration: f64,
    pub fps: f64,
    pub layers: Vec<Layer>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Project {
    pub name: String,
    pub comps: Vec<Comp>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolates() {
        let mut p = Prop::new([0.0, 0.0]);
        p.keys.push(Key { time: 0.0, value: [0.0, 0.0] });
        p.keys.push(Key { time: 2.0, value: [100.0, 50.0] });
        assert_eq!(p.at(1.0), [50.0, 25.0]);
        assert_eq!(p.at(5.0), [100.0, 50.0]);
    }
}
