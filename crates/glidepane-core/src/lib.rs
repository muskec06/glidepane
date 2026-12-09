//! Scene description and reactive properties.
//!
//! Phase 0 skeleton: a flat list of draw nodes and a versioned property cell.
//! The retained scene with dirty tracking arrives in phase-0/04.

/// Straight (non-premultiplied) 8-bit RGBA colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::rgba(r, g, b, 255)
    }
}

/// Axis-aligned rectangle in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
}

/// One drawing instruction.
#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    FillRect { rect: Rect, color: Color },
}

/// What a renderer draws: a background and nodes in painting order.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub width: u32,
    pub height: u32,
    pub background: Color,
    pub nodes: Vec<Node>,
}

impl Scene {
    pub fn new(width: u32, height: u32, background: Color) -> Self {
        Self { width, height, background, nodes: Vec::new() }
    }

    pub fn fill_rect(&mut self, rect: Rect, color: Color) -> &mut Self {
        self.nodes.push(Node::FillRect { rect, color });
        self
    }
}

/// A value with a change counter, so dependants can tell whether it changed.
#[derive(Clone, Debug, Default)]
pub struct Property<T> {
    value: T,
    version: u64,
}

impl<T: PartialEq> Property<T> {
    pub fn new(value: T) -> Self {
        Self { value, version: 0 }
    }

    pub fn get(&self) -> &T {
        &self.value
    }

    /// Sets the value; the version only advances when the value differs.
    pub fn set(&mut self, value: T) {
        if self.value != value {
            self.value = value;
            self.version += 1;
        }
    }

    pub fn version(&self) -> u64 {
        self.version
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn property_version_advances_only_on_change() {
        let mut p = Property::new(1);
        p.set(1);
        assert_eq!(p.version(), 0);
        p.set(2);
        assert_eq!((*p.get(), p.version()), (2, 1));
    }

    #[test]
    fn scene_keeps_painting_order() {
        let mut s = Scene::new(10, 10, Color::rgb(0, 0, 0));
        s.fill_rect(Rect::new(0.0, 0.0, 1.0, 1.0), Color::rgb(1, 1, 1))
            .fill_rect(Rect::new(1.0, 1.0, 1.0, 1.0), Color::rgb(2, 2, 2));
        assert_eq!(s.nodes.len(), 2);
    }
}
