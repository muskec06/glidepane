//! The retained scene: a tree of typed nodes, property bindings to signals,
//! and damage (dirty-region) tracking.
//!
//! Coordinates are logical pixels; each node's geometry is in the coordinate
//! space of its parent group. The root is a group with no transform.

use crate::Color;
use crate::reactive::{Store, Tracker, stale};
use kurbo::{Affine, BezPath, Point, Rect, RoundedRect, Shape};
use std::sync::Arc;

/// Past this many damage rectangles in a frame they become one union.
const MERGE_MAX: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub u32);

#[derive(Clone, Debug, PartialEq)]
pub enum Paint {
    Solid(Color),
    /// Linear gradient between two points; stops are (offset 0..1, colour).
    Linear {
        start: Point,
        end: Point,
        stops: Vec<(f32, Color)>,
    },
}

impl From<Color> for Paint {
    fn from(c: Color) -> Self {
        Paint::Solid(c)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokeStyle {
    pub width: f64,
    pub color: Color,
    /// Round caps and joins (otherwise butt caps, miter joins).
    pub round: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

/// Straight RGBA8 pixels, shared; equality is identity.
#[derive(Clone, Debug)]
pub struct ImageData(pub Arc<ImagePixels>);

#[derive(Debug)]
pub struct ImagePixels {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl PartialEq for ImageData {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum NodeKind {
    /// Children are drawn with `transform`, clipped to `clip` (in the
    /// group's own coordinates) and composited with `opacity`.
    Group {
        transform: Affine,
        clip: Option<RoundedRect>,
        opacity: f32,
        /// Gaussian blur of the children (standard deviation, px); 0 = none.
        blur: f32,
    },
    /// A blurred rounded rectangle (a drop shadow); `blur` is the standard
    /// deviation in px.
    Shadow {
        rect: RoundedRect,
        blur: f64,
        color: Color,
    },
    /// A border is drawn inside the rectangle.
    Rect {
        rect: RoundedRect,
        fill: Option<Paint>,
        border: Option<(f64, Color)>,
    },
    Path {
        path: BezPath,
        fill: Option<Paint>,
        stroke: Option<StrokeStyle>,
    },
    /// One line box: `origin` is its top-left, text is aligned within `width`.
    Text {
        text: String,
        origin: Point,
        width: f64,
        size: f32,
        weight: f32,
        color: Color,
        align: Align,
        /// Lines drawn (wrapped text); the bounds reach `lines` line heights.
        lines: u32,
    },
    Image {
        rect: Rect,
        image: ImageData,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub kind: NodeKind,
    pub visible: bool,
    pub children: Vec<NodeId>,
    parent: Option<NodeId>,
}

impl Node {
    pub fn parent(&self) -> Option<NodeId> {
        self.parent
    }

    /// Bounds of this node alone in its parent's coordinates, with a margin
    /// for anti-aliasing. Groups have none of their own.
    pub fn local_bounds(&self) -> Option<Rect> {
        let r = match &self.kind {
            NodeKind::Group { .. } => return None,
            NodeKind::Rect { rect, .. } => rect.rect(),
            // vello cuts the kernel at 2.5 standard deviations
            NodeKind::Shadow { rect, blur, .. } => rect.rect().inflate(blur * 3.0, blur * 3.0),
            NodeKind::Path { path, stroke, .. } => {
                let w = stroke.map(|s| s.width).unwrap_or(0.0);
                // round caps extend by w/2, miter joins can extend further
                let m = if stroke.is_some_and(|s| !s.round) { w * 2.0 } else { w / 2.0 };
                path.bounding_box().inflate(m, m)
            }
            NodeKind::Text { origin, width, size, lines, .. } => {
                Rect::new(origin.x, origin.y, origin.x + width, origin.y + *size as f64 * 1.5 * (*lines).max(1) as f64)
            }
            NodeKind::Image { rect, .. } => *rect,
        };
        Some(r.inflate(1.0, 1.0))
    }
}

type BindFn = Box<dyn Fn(&Tracker, &mut Node)>;

struct Binding {
    node: NodeId,
    f: BindFn,
    deps: Vec<(usize, u64)>,
    fresh: bool,
}

/// Integer pixel rectangle (x, y, width, height).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl IRect {
    pub fn area(&self) -> u64 {
        self.w as u64 * self.h as u64
    }

    fn x1(&self) -> u32 {
        self.x + self.w
    }

    fn y1(&self) -> u32 {
        self.y + self.h
    }

    fn touches(&self, o: &IRect) -> bool {
        self.x <= o.x1() && o.x <= self.x1() && self.y <= o.y1() && o.y <= self.y1()
    }

    fn union(&self, o: &IRect) -> IRect {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        IRect { x, y, w: self.x1().max(o.x1()) - x, h: self.y1().max(o.y1()) - y }
    }

    pub fn to_rect(self) -> Rect {
        Rect::new(self.x as f64, self.y as f64, self.x1() as f64, self.y1() as f64)
    }
}

pub struct Scene {
    pub width: u32,
    pub height: u32,
    /// Must be opaque: renderers rely on it.
    pub background: Color,
    nodes: Vec<Option<Node>>,
    bindings: Vec<Binding>,
    damage: Vec<Rect>,
}

impl Scene {
    pub const ROOT: NodeId = NodeId(0);

    pub fn new(width: u32, height: u32, background: Color) -> Self {
        let root = Node {
            kind: NodeKind::Group { transform: Affine::IDENTITY, clip: None, opacity: 1.0, blur: 0.0 },
            visible: true,
            children: Vec::new(),
            parent: None,
        };
        let full = Rect::new(0.0, 0.0, width as f64, height as f64);
        Self {
            width,
            height,
            background: background.with_alpha(255),
            nodes: vec![Some(root)],
            bindings: Vec::new(),
            damage: vec![full],
        }
    }

    pub fn node(&self, id: NodeId) -> &Node {
        self.nodes[id.0 as usize].as_ref().expect("live node")
    }

    /// Adds `kind` as the last child of `parent`.
    pub fn add(&mut self, parent: NodeId, kind: NodeKind) -> NodeId {
        let id = NodeId(self.nodes.len() as u32);
        self.nodes.push(Some(Node { kind, visible: true, children: Vec::new(), parent: Some(parent) }));
        self.nodes[parent.0 as usize].as_mut().expect("live parent").children.push(id);
        self.damage_subtree(id);
        id
    }

    pub fn group(&mut self, parent: NodeId, transform: Affine) -> NodeId {
        self.add(parent, NodeKind::Group { transform, clip: None, opacity: 1.0, blur: 0.0 })
    }

    /// Moves `id` to the end of its parent's children (drawn last).
    pub fn raise(&mut self, id: NodeId) {
        let Some(p) = self.node(id).parent else { return };
        let ch = &mut self.nodes[p.0 as usize].as_mut().expect("live parent").children;
        ch.retain(|c| *c != id);
        ch.push(id);
        self.damage_subtree(id);
    }

    /// Removes `id` and its subtree (and their bindings).
    pub fn remove(&mut self, id: NodeId) {
        assert!(id != Self::ROOT, "the root cannot be removed");
        self.damage_subtree(id);
        let mut stack = vec![id];
        let mut removed = Vec::new();
        while let Some(n) = stack.pop() {
            if let Some(node) = self.nodes[n.0 as usize].take() {
                stack.extend(node.children);
                removed.push(n);
            }
        }
        self.bindings.retain(|b| !removed.contains(&b.node));
        for n in self.nodes.iter_mut().flatten() {
            n.children.retain(|c| *c != id);
        }
    }

    /// Changes a node directly; damage is recorded.
    pub fn edit(&mut self, id: NodeId, f: impl FnOnce(&mut Node)) {
        let before = self.subtree_bounds(id);
        let old = self.node(id).clone();
        f(self.nodes[id.0 as usize].as_mut().expect("live node"));
        if *self.node(id) != old {
            self.damage.extend(before);
            self.damage_subtree(id);
        }
    }

    /// Binds node properties to signals: `f` reads signals through the
    /// tracker and writes the node; it re-runs only when a signal it read
    /// changed (see [`Scene::update`]).
    pub fn bind(&mut self, id: NodeId, f: impl Fn(&Tracker, &mut Node) + 'static) {
        self.bindings.push(Binding { node: id, f: Box::new(f), deps: Vec::new(), fresh: true });
    }

    /// Re-runs stale bindings; returns how many ran.
    pub fn update(&mut self, store: &Store) -> usize {
        let mut ran = 0;
        let mut bindings = std::mem::take(&mut self.bindings);
        for b in &mut bindings {
            if !b.fresh && !stale(store, &b.deps) {
                continue;
            }
            ran += 1;
            let before = self.subtree_bounds(b.node);
            let mut node = self.node(b.node).clone();
            let t = Tracker::new(store);
            (b.f)(&t, &mut node);
            b.deps = t.into_deps();
            b.fresh = false;
            if node != *self.node(b.node) {
                self.nodes[b.node.0 as usize] = Some(node);
                self.damage.extend(before);
                self.damage_subtree(b.node);
            }
        }
        bindings.append(&mut self.bindings); // bindings added during update (none today)
        self.bindings = bindings;
        ran
    }

    /// Transform from `id`'s own coordinates to the scene (for groups this
    /// includes the group's transform; for leaves it is the parent chain).
    pub fn world_transform(&self, id: NodeId) -> Affine {
        let mut t = Affine::IDENTITY;
        let mut cur = Some(id);
        while let Some(n) = cur {
            let node = self.node(n);
            if let NodeKind::Group { transform, .. } = node.kind {
                t = transform * t;
            }
            cur = node.parent;
        }
        t
    }

    /// Scene-space bounds of `id` and everything below it, clipped by the
    /// clips of its group ancestors.
    pub fn subtree_bounds(&self, id: NodeId) -> Option<Rect> {
        let node = self.nodes.get(id.0 as usize)?.as_ref()?;
        if !node.visible {
            return None;
        }
        let parent_t = node.parent.map(|p| self.world_transform(p)).unwrap_or(Affine::IDENTITY);
        let mut out = self.bounds_in(id, parent_t);
        // ancestors' clips
        let mut cur = node.parent;
        while let (Some(p), Some(b)) = (cur, out) {
            let pn = self.node(p);
            if let NodeKind::Group { clip: Some(c), .. } = pn.kind {
                let clip = self.world_transform(p).transform_rect_bbox(c.rect());
                let i = b.intersect(clip);
                out = (i.width() > 0.0 && i.height() > 0.0).then_some(i);
            }
            cur = pn.parent;
        }
        out
    }

    fn bounds_in(&self, id: NodeId, parent_t: Affine) -> Option<Rect> {
        let node = self.node(id);
        if !node.visible {
            return None;
        }
        match &node.kind {
            NodeKind::Group { transform, clip, blur, .. } => {
                let t = parent_t * *transform;
                let spread = *blur as f64 * 3.0 * t.as_coeffs()[0].hypot(t.as_coeffs()[1]);
                let mut acc: Option<Rect> = None;
                for c in &node.children {
                    if let Some(b) = self.bounds_in(*c, t) {
                        acc = Some(acc.map_or(b, |a| a.union(b)));
                    }
                }
                let out = match (acc, clip) {
                    (Some(a), Some(c)) => {
                        let i = a.intersect(t.transform_rect_bbox(c.rect()));
                        (i.width() > 0.0 && i.height() > 0.0).then_some(i)
                    }
                    (a, _) => a,
                };
                out.map(|r| r.inflate(spread, spread))
            }
            _ => node.local_bounds().map(|b| parent_t.transform_rect_bbox(b)),
        }
    }

    fn damage_subtree(&mut self, id: NodeId) {
        if let Some(b) = self.subtree_bounds(id) {
            self.damage.push(b);
        }
    }

    /// The whole scene as one pixel rectangle.
    pub fn full_rect(&self) -> IRect {
        IRect { x: 0, y: 0, w: self.width, h: self.height }
    }

    /// Sets the root group's transform (a scale for a larger display) and
    /// the pixel size, and marks everything for redraw.
    pub fn set_root(&mut self, transform: Affine, width: u32, height: u32) {
        if let Some(NodeKind::Group { transform: t, .. }) = self.nodes[0].as_mut().map(|n| &mut n.kind) {
            *t = transform;
        }
        self.width = width;
        self.height = height;
        self.damage_all();
    }

    /// Marks the whole scene for redraw.
    pub fn damage_all(&mut self) {
        self.damage.push(Rect::new(0.0, 0.0, self.width as f64, self.height as f64));
    }

    /// Returns the regions to redraw since the last call, as pixel
    /// rectangles inside the scene: touching rectangles are merged; more
    /// than `max_rects`, or more than 60% of the screen, becomes one union.
    pub fn take_damage(&mut self, max_rects: usize) -> Vec<IRect> {
        let damage = std::mem::take(&mut self.damage);
        let mut rects: Vec<IRect> = damage.into_iter().filter_map(|r| self.to_pixels(r)).collect();
        // many small regions (a large animated grid): one union at once; the
        // pairwise merge below restarts after each merge, cubic in the count
        if rects.len() > MERGE_MAX
            && let Some(first) = rects.first().copied()
        {
            rects = vec![rects.iter().fold(first, |a, r| a.union(r))];
        }
        let mut merged = true;
        while merged {
            merged = false;
            'outer: for i in 0..rects.len() {
                for j in i + 1..rects.len() {
                    if rects[i].touches(&rects[j]) {
                        rects[i] = rects[i].union(&rects[j]);
                        rects.swap_remove(j);
                        merged = true;
                        break 'outer;
                    }
                }
            }
        }
        let area: u64 = rects.iter().map(IRect::area).sum();
        if (rects.len() > max_rects.max(1) || area * 10 > self.width as u64 * self.height as u64 * 6)
            && let Some(first) = rects.first().copied()
        {
            rects = vec![rects.iter().fold(first, |a, r| a.union(r))];
        }
        rects
    }

    fn to_pixels(&self, r: Rect) -> Option<IRect> {
        let r = r.expand();
        let x0 = r.x0.max(0.0) as u32;
        let y0 = r.y0.max(0.0) as u32;
        let x1 = (r.x1.max(0.0) as u32).min(self.width);
        let y1 = (r.y1.max(0.0) as u32).min(self.height);
        // lazily: off-screen rects have x0 > x1
        (x1 > x0 && y1 > y0).then(|| IRect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 })
    }

    /// Visits visible nodes in painting order: `f(id, node, transform_of_parent)`.
    pub fn walk(&self, mut f: impl FnMut(NodeId, &Node, Affine, Walk)) {
        self.walk_in(Self::ROOT, Affine::IDENTITY, &mut f);
    }

    fn walk_in(&self, id: NodeId, parent_t: Affine, f: &mut impl FnMut(NodeId, &Node, Affine, Walk)) {
        let node = self.node(id);
        if !node.visible {
            return;
        }
        f(id, node, parent_t, Walk::Enter);
        if let NodeKind::Group { transform, .. } = node.kind {
            let t = parent_t * transform;
            for c in &node.children {
                self.walk_in(*c, t, f);
            }
            f(id, node, parent_t, Walk::Leave);
        }
    }
}

/// Whether [`Scene::walk`] is entering a node or leaving a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Walk {
    Enter,
    Leave,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, y: f64, w: f64, h: f64) -> NodeKind {
        NodeKind::Rect {
            rect: RoundedRect::new(x, y, x + w, y + h, 0.0),
            fill: Some(Color::rgb(255, 0, 0).into()),
            border: None,
        }
    }

    #[test]
    fn first_damage_is_everything_then_nothing() {
        let mut s = Scene::new(100, 50, Color::rgb(0, 0, 0));
        s.add(Scene::ROOT, rect(10.0, 10.0, 5.0, 5.0));
        assert_eq!(s.take_damage(4), vec![IRect { x: 0, y: 0, w: 100, h: 50 }]);
        assert!(s.take_damage(4).is_empty());
    }

    #[test]
    fn many_damage_rects_become_one_union() {
        let mut s = Scene::new(1000, 500, Color::rgb(0, 0, 0));
        s.take_damage(4);
        for i in 0..5000 {
            s.damage.push(Rect::new(
                (i % 300) as f64 * 3.0,
                (i / 300) as f64 * 3.0,
                (i % 300) as f64 * 3.0 + 1.0,
                (i / 300) as f64 * 3.0 + 1.0,
            ));
        }
        let d = s.take_damage(4);
        assert_eq!(d.len(), 1);
        assert!(d[0].w >= 898 && d[0].h >= 49, "{d:?}");
    }

    #[test]
    fn binding_runs_only_on_change_and_damages_old_and_new() {
        let mut st = Store::new();
        let x = st.signal(10.0f64);
        let mut s = Scene::new(200, 100, Color::rgb(0, 0, 0));
        let n = s.add(Scene::ROOT, rect(10.0, 10.0, 10.0, 10.0));
        s.bind(n, move |t, node| node.kind = rect(*t.get(x), 10.0, 10.0, 10.0));
        assert_eq!(s.update(&st), 1);
        s.take_damage(4);
        assert_eq!(s.update(&st), 0);
        st.set(x, 100.0);
        assert_eq!(s.update(&st), 1);
        let d = s.take_damage(4);
        // old (9..21) and new (99..111) do not touch: two rects
        assert_eq!(d, vec![IRect { x: 9, y: 9, w: 12, h: 12 }, IRect { x: 99, y: 9, w: 12, h: 12 }]);
    }

    #[test]
    fn group_transform_and_clip_shape_bounds() {
        let mut s = Scene::new(200, 200, Color::rgb(0, 0, 0));
        let g = s.group(Scene::ROOT, Affine::translate((50.0, 0.0)));
        let r = s.add(g, rect(0.0, 0.0, 100.0, 10.0));
        assert_eq!(s.subtree_bounds(r), Some(Rect::new(49.0, -1.0, 151.0, 11.0)));
        s.edit(g, |n| {
            if let NodeKind::Group { clip, .. } = &mut n.kind {
                *clip = Some(RoundedRect::new(0.0, 0.0, 20.0, 20.0, 0.0));
            }
        });
        assert_eq!(s.subtree_bounds(r), Some(Rect::new(50.0, 0.0, 70.0, 11.0)));
    }

    #[test]
    fn many_rects_collapse_to_union() {
        let mut s = Scene::new(400, 400, Color::rgb(0, 0, 0));
        s.take_damage(4);
        for i in 0..6 {
            s.add(Scene::ROOT, rect(i as f64 * 50.0, 0.0, 10.0, 10.0));
        }
        let d = s.take_damage(4);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0], IRect { x: 0, y: 0, w: 261, h: 11 });
    }

    #[test]
    fn remove_drops_node_bindings_and_damages() {
        let st = Store::new();
        let mut s = Scene::new(100, 100, Color::rgb(0, 0, 0));
        let n = s.add(Scene::ROOT, rect(0.0, 0.0, 10.0, 10.0));
        s.bind(n, |_, _| {});
        s.take_damage(4);
        s.remove(n);
        assert_eq!(s.update(&st), 0);
        assert_eq!(s.take_damage(4).len(), 1);
        assert!(s.node(Scene::ROOT).children.is_empty());
    }

    #[test]
    fn damage_of_a_node_moved_off_screen() {
        let mut st = Store::new();
        let x = st.signal(10.0f64);
        let mut s = Scene::new(100, 100, Color::rgb(0, 0, 0));
        let n = s.add(
            Scene::ROOT,
            NodeKind::Rect { rect: RoundedRect::new(0.0, 0.0, 0.0, 0.0, 0.0), fill: None, border: None },
        );
        s.bind(n, move |t, n| {
            let x = *t.get(x);
            n.kind = NodeKind::Rect {
                rect: RoundedRect::new(x, 10.0, x + 20.0, 30.0, 0.0),
                fill: Some(Color::rgb(255, 255, 255).into()),
                border: None,
            };
        });
        s.update(&st);
        s.take_damage(4);
        st.set(x, 500.0);
        s.update(&st);
        let d = s.take_damage(4);
        assert_eq!(d.len(), 1, "only the old place: {d:?}");
    }
}
