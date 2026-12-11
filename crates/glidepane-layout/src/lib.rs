//! Layout for Glidepane (docs/ui-language-v0.md §3 "Placement") on taffy:
//!
//! - `Box` (group, rect, screen, component roots): children placed with `at`;
//!   a child without a size fills the rest of the box, text takes its
//!   measured size, a layout its content size.
//! - `Row`, `Column`: flexbox with `gap`, `padding`, `align`, `grow`.
//! - `Grid`: equal columns, rows sized by content, `cell` placement.
//!
//! Text is measured by the caller's function (the renderer's fonts). taffy
//! caches results: after `set_text` or `set_style` only the changed node and
//! its ancestors are laid out again.

use taffy::compute_leaf_layout;
use taffy::prelude::*;

/// A width or height.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Dim {
    /// Natural size (see the module docs).
    #[default]
    Auto,
    Px(f32),
    /// To the parent's edge.
    Fill,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Al {
    #[default]
    Start,
    Center,
    End,
    Fill,
}

/// Text to measure.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TextStyle {
    pub text: String,
    pub size: f32,
    pub weight: f32,
    /// Wrap at the available width.
    pub wrap: bool,
    /// Maximum lines (the renderer ends the last one with an ellipsis).
    pub lines: Option<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Box,
    Row,
    Column,
    Grid { columns: u16 },
    Text(TextStyle),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub at: (f32, f32),
    pub w: Dim,
    pub h: Dim,
    pub grow: f32,
    /// Row, Column, Grid: space between children.
    pub gap: f32,
    /// Top, right, bottom, left.
    pub padding: [f32; 4],
    /// Row/Column: main and cross axis alignment of the children.
    pub align: (Al, Al),
    /// Grid child: column, row (0-based), columns, rows spanned.
    pub cell: Option<(u16, u16, u16, u16)>,
    /// Out of the layout (a false `if`): no space, no box.
    pub gone: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            at: (0.0, 0.0),
            w: Dim::Auto,
            h: Dim::Auto,
            grow: 0.0,
            gap: 0.0,
            padding: [0.0; 4],
            align: (Al::Start, Al::Fill),
            cell: None,
            gone: false,
        }
    }
}

impl Style {
    pub fn at(x: f32, y: f32) -> Self {
        Self { at: (x, y), ..Self::default() }
    }
    pub fn size(mut self, w: Dim, h: Dim) -> Self {
        self.w = w;
        self.h = h;
        self
    }
    pub fn px(w: f32, h: f32) -> Self {
        Self::default().size(Dim::Px(w), Dim::Px(h))
    }
}

/// Box in root coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Frame {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

struct Node {
    kind: Kind,
    style: Style,
    parent: Option<usize>,
}

pub struct Layout {
    tree: TaffyTree<usize>,
    nodes: Vec<Node>,
    ids: Vec<NodeId>,
    frames: Vec<Frame>,
    /// Per node: how far its children are scrolled (x, y), and the extent of
    /// its children before scrolling (width, height from its top left).
    scroll: Vec<(f32, f32)>,
    content: Vec<(f32, f32)>,
}

impl Default for Layout {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout {
    pub fn new() -> Self {
        Self { tree: TaffyTree::new(), nodes: vec![], ids: vec![], frames: vec![], scroll: vec![], content: vec![] }
    }

    /// Adds a node under `parent` (None: a root). Returns its index.
    pub fn add(&mut self, parent: Option<usize>, kind: Kind, style: Style) -> usize {
        let i = self.nodes.len();
        let ts = taffy_style(&kind, &style, parent.map(|p| &self.nodes[p].kind));
        let id = self.tree.new_leaf_with_context(ts, i).expect("taffy node");
        if let Some(p) = parent {
            self.tree.add_child(self.ids[p], id).expect("taffy child");
        }
        self.nodes.push(Node { kind, style, parent });
        self.ids.push(id);
        self.frames.push(Frame::default());
        self.scroll.push((0.0, 0.0));
        self.content.push((0.0, 0.0));
        i
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn kind(&self, i: usize) -> &Kind {
        &self.nodes[i].kind
    }

    /// Changes a text; it is measured again at the next `compute`. No-op if unchanged.
    pub fn set_text(&mut self, i: usize, text: &str) {
        if let Kind::Text(t) = &mut self.nodes[i].kind
            && t.text != text
        {
            t.text = text.to_string();
            self.tree.mark_dirty(self.ids[i]).expect("dirty");
        }
    }

    /// Replaces a text's style (font size, weight, wrap, lines); measured again at the next `compute`.
    pub fn set_text_style(&mut self, i: usize, style: TextStyle) {
        if let Kind::Text(t) = &mut self.nodes[i].kind
            && *t != style
        {
            *t = style;
            self.tree.mark_dirty(self.ids[i]).expect("dirty");
        }
    }

    pub fn set_style(&mut self, i: usize, style: Style) {
        if self.nodes[i].style == style {
            return;
        }
        self.nodes[i].style = style;
        let ts = taffy_style(&self.nodes[i].kind, &style, self.nodes[i].parent.map(|p| &self.nodes[p].kind));
        self.tree.set_style(self.ids[i], ts).expect("style");
    }

    /// Lays out the tree of `root` in a `w` x `h` box. `measure(text, max_width)`
    /// returns the text's (width, height); `max_width` is set when it may wrap.
    pub fn compute(
        &mut self,
        root: usize,
        w: f32,
        h: f32,
        measure: &mut impl FnMut(&TextStyle, Option<f32>) -> (f32, f32),
    ) {
        let mut rs = self.tree.style(self.ids[root]).expect("root").clone();
        let size = Size { width: length(w), height: length(h) };
        if rs.size != size || rs.position != Position::Relative {
            rs.size = size;
            rs.position = Position::Relative;
            rs.inset = Rect { left: auto(), right: auto(), top: auto(), bottom: auto() };
            self.tree.set_style(self.ids[root], rs).expect("root style");
        }
        let nodes = &self.nodes;
        self.tree
            .compute_layout_with_measure(
                self.ids[root],
                Size { width: AvailableSpace::Definite(w), height: AvailableSpace::Definite(h) },
                |inputs, _id, ctx, style| {
                    let text = ctx.and_then(|i| match &nodes[*i].kind {
                        Kind::Text(t) => Some(t),
                        _ => None,
                    });
                    compute_leaf_layout(
                        inputs,
                        style,
                        |_, _| 0.0,
                        |known, avail| match text {
                            None => Size::ZERO,
                            Some(t) => {
                                let max = if t.wrap {
                                    known.width.or(match avail.width {
                                        AvailableSpace::Definite(x) => Some(x),
                                        AvailableSpace::MinContent => Some(0.0),
                                        AvailableSpace::MaxContent => None,
                                    })
                                } else {
                                    None
                                };
                                let (mw, mh) = measure(t, max);
                                Size { width: known.width.unwrap_or(mw), height: known.height.unwrap_or(mh) }
                            }
                        },
                    )
                },
            )
            .expect("layout");
        self.place(root, 0.0, 0.0);
    }

    fn place(&mut self, i: usize, ox: f32, oy: f32) {
        let l = *self.tree.layout(self.ids[i]).expect("layout");
        let f = Frame { x: ox + l.location.x, y: oy + l.location.y, w: l.size.width, h: l.size.height };
        self.frames[i] = f;
        let children: Vec<NodeId> = self.tree.children(self.ids[i]).expect("children");
        let (sx, sy) = self.scroll[i];
        let mut extent = (0.0f32, 0.0f32);
        for c in children {
            let cl = *self.tree.layout(c).expect("layout");
            extent.0 = extent.0.max(cl.location.x + cl.size.width);
            extent.1 = extent.1.max(cl.location.y + cl.size.height);
            let ci = *self.tree.get_node_context(c).expect("ctx");
            self.place(ci, f.x - sx, f.y - sy);
        }
        self.content[i] = extent;
    }

    /// Places the tree of `root` again after `set_scroll` (no new layout).
    pub fn replace(&mut self, root: usize) {
        self.place(root, 0.0, 0.0);
    }

    /// Scrolls the children of `i` by (x, y); takes effect at the next
    /// `compute` or `replace`.
    pub fn set_scroll(&mut self, i: usize, x: f32, y: f32) {
        self.scroll[i] = (x, y);
    }

    /// Width and height the children of `i` take from its top left (unscrolled).
    pub fn content(&self, i: usize) -> (f32, f32) {
        self.content[i]
    }

    /// The node's box after `compute`, in root coordinates.
    pub fn frame(&self, i: usize) -> Frame {
        self.frames[i]
    }
}

fn dim(d: Dim) -> Dimension {
    match d {
        Dim::Auto => Dimension::auto(),
        Dim::Px(v) => length(v),
        Dim::Fill => percent(1.0),
    }
}

fn dim_no_fill(d: Dim) -> Dimension {
    match d {
        Dim::Fill => Dimension::auto(),
        d => dim(d),
    }
}

fn justify(a: Al) -> JustifyContent {
    match a {
        Al::Start | Al::Fill => JustifyContent::START,
        Al::Center => JustifyContent::CENTER,
        Al::End => JustifyContent::END,
    }
}

fn items(a: Al) -> AlignItems {
    match a {
        Al::Start => AlignItems::START,
        Al::Center => AlignItems::CENTER,
        Al::End => AlignItems::END,
        Al::Fill => AlignItems::STRETCH,
    }
}

fn taffy_style(kind: &Kind, s: &Style, parent: Option<&Kind>) -> taffy::Style {
    let mut t = taffy::Style {
        padding: Rect {
            top: length(s.padding[0]),
            right: length(s.padding[1]),
            bottom: length(s.padding[2]),
            left: length(s.padding[3]),
        },
        gap: Size { width: length(s.gap), height: length(s.gap) },
        ..Default::default()
    };
    match kind {
        Kind::Box | Kind::Text(_) => t.display = Display::Flex,
        Kind::Row | Kind::Column => {
            t.display = Display::Flex;
            t.flex_direction = if *kind == Kind::Row { FlexDirection::Row } else { FlexDirection::Column };
            t.justify_content = justify(s.align.0);
            t.align_items = items(s.align.1);
        }
        Kind::Grid { columns } => {
            t.display = Display::Grid;
            t.grid_template_columns = vec![repeat(RepetitionCount::Count((*columns).max(1)), vec![fr(1.0)])];
            t.grid_auto_rows = vec![auto()];
        }
    }
    if s.gone {
        t.display = Display::None;
    }
    match parent {
        Some(p @ (Kind::Row | Kind::Column)) => {
            t.position = Position::Relative;
            let row = *p == Kind::Row;
            let (main, cross) = if row { (s.w, s.h) } else { (s.h, s.w) };
            t.flex_grow = if main == Dim::Fill && s.grow == 0.0 { 1.0 } else { s.grow };
            t.flex_shrink = if matches!(main, Dim::Px(_)) { 0.0 } else { 1.0 };
            let main_dim = dim_no_fill(main);
            let cross_dim = dim_no_fill(cross);
            if cross == Dim::Fill {
                t.align_self = Some(AlignSelf::STRETCH);
            }
            t.size = if row {
                Size { width: main_dim, height: cross_dim }
            } else {
                Size { width: cross_dim, height: main_dim }
            };
        }
        Some(Kind::Grid { .. }) => {
            t.position = Position::Relative;
            t.size = Size { width: dim_no_fill(s.w), height: dim_no_fill(s.h) };
            if let Some((c, r, cs, rs)) = s.cell {
                // grid lines are i16 in taffy: cap far above any real grid
                t.grid_column = Line { start: line((c.min(MAX_CELL) + 1) as i16), end: span(cs.clamp(1, MAX_CELL)) };
                t.grid_row = Line { start: line((r.min(MAX_CELL) + 1) as i16), end: span(rs.clamp(1, MAX_CELL)) };
            }
        }
        // placed with `at` in a box (or the root)
        _ => {
            t.position = Position::Absolute;
            t.inset = Rect { left: length(s.at.0), top: length(s.at.1), right: auto(), bottom: auto() };
            let natural_fills = matches!(kind, Kind::Box);
            let w_fill = s.w == Dim::Fill || (s.w == Dim::Auto && natural_fills);
            let h_fill = s.h == Dim::Fill || (s.h == Dim::Auto && natural_fills);
            if w_fill {
                t.inset.right = length(0.0);
            }
            if h_fill {
                t.inset.bottom = length(0.0);
            }
            t.size = Size {
                width: if w_fill { Dimension::auto() } else { dim(s.w) },
                height: if h_fill { Dimension::auto() } else { dim(s.h) },
            };
        }
    }
    t
}

/// Largest grid cell index or span (taffy grid lines are i16).
const MAX_CELL: u16 = 1000;

#[cfg(test)]
mod tests {
    use super::*;

    /// 10 px per character, 20 px per line; wraps at the given width.
    fn fixed(t: &TextStyle, max: Option<f32>) -> (f32, f32) {
        let w = t.text.len() as f32 * 10.0;
        match max {
            Some(m) if t.wrap && w > m => {
                let per = (m / 10.0).floor().max(1.0);
                let lines = (t.text.len() as f32 / per).ceil();
                let lines = t.lines.map_or(lines, |l| lines.min(l as f32));
                (per * 10.0, lines * 20.0)
            }
            _ => (w, 20.0),
        }
    }

    fn txt(s: &str) -> Kind {
        Kind::Text(TextStyle { text: s.into(), size: 14.0, weight: 400.0, ..Default::default() })
    }

    fn f(x: f32, y: f32, w: f32, h: f32) -> Frame {
        Frame { x, y, w, h }
    }

    #[test]
    fn absolute_box_children() {
        let mut l = Layout::new();
        let root = l.add(None, Kind::Box, Style::default());
        let a = l.add(Some(root), Kind::Box, Style::at(10.0, 20.0).size(Dim::Px(50.0), Dim::Px(30.0)));
        let rest = l.add(Some(root), Kind::Box, Style::at(100.0, 50.0));
        let t = l.add(Some(root), txt("abc"), Style::at(5.0, 5.0));
        let wide = l.add(Some(root), Kind::Box, Style::at(0.0, 47.0).size(Dim::Fill, Dim::Px(1.0)));
        l.compute(root, 800.0, 480.0, &mut fixed);
        assert_eq!(l.frame(a), f(10.0, 20.0, 50.0, 30.0));
        assert_eq!(l.frame(rest), f(100.0, 50.0, 700.0, 430.0));
        assert_eq!(l.frame(t), f(5.0, 5.0, 30.0, 20.0));
        assert_eq!(l.frame(wide), f(0.0, 47.0, 800.0, 1.0));
    }

    #[test]
    fn row_with_spacer_and_cross_center() {
        let mut l = Layout::new();
        let root = l.add(None, Kind::Box, Style::default());
        let st =
            Style { padding: [0.0, 20.0, 0.0, 20.0], gap: 10.0, align: (Al::Start, Al::Center), ..Style::default() };
        let row = l.add(Some(root), Kind::Row, st.size(Dim::Fill, Dim::Px(48.0)));
        let title = l.add(Some(row), txt("Line 3"), Style::default());
        let spacer = l.add(Some(row), Kind::Box, Style { grow: 1.0, ..Style::default() });
        let pill = l.add(Some(row), Kind::Box, Style::px(96.0, 26.0));
        let clock = l.add(Some(row), txt("14:32"), Style::default());
        l.compute(root, 800.0, 480.0, &mut fixed);
        assert_eq!(l.frame(title), f(20.0, 14.0, 60.0, 20.0));
        assert_eq!(l.frame(clock), f(730.0, 14.0, 50.0, 20.0));
        assert_eq!(l.frame(pill), f(624.0, 11.0, 96.0, 26.0));
        assert_eq!(l.frame(spacer).w, 800.0 - 40.0 - 30.0 - 60.0 - 96.0 - 50.0);
    }

    #[test]
    fn equal_buttons_in_a_row() {
        let mut l = Layout::new();
        let root = l.add(None, Kind::Box, Style::default());
        let st = Style { gap: 12.0, ..Style::at(20.0, 396.0) };
        let row = l.add(Some(root), Kind::Row, st.size(Dim::Px(760.0), Dim::Px(64.0)));
        let b: Vec<usize> =
            (0..4).map(|_| l.add(Some(row), Kind::Box, Style { grow: 1.0, ..Style::default() })).collect();
        l.compute(root, 800.0, 480.0, &mut fixed);
        for (k, i) in b.iter().enumerate() {
            assert_eq!(l.frame(*i), f(20.0 + k as f32 * 193.0, 396.0, 181.0, 64.0));
        }
    }

    #[test]
    fn column_and_bottom_aligned_row() {
        let mut l = Layout::new();
        let root = l.add(None, Kind::Box, Style::default());
        let tile = l.add(Some(root), Kind::Box, Style::at(326.0, 64.0).size(Dim::Px(146.0), Dim::Px(84.0)));
        let cs = Style { padding: [14.0; 4], gap: 4.0, ..Style::default() };
        let col = l.add(Some(tile), Kind::Column, cs.size(Dim::Fill, Dim::Fill));
        let label = l.add(Some(col), txt("Temp"), Style::default());
        let row = l.add(Some(col), Kind::Row, Style { gap: 5.0, align: (Al::Start, Al::End), ..Style::default() });
        let value = l.add(Some(row), txt("68.4"), Style::default());
        let unit = l.add(Some(row), txt("C"), Style::default());
        l.compute(root, 800.0, 480.0, &mut fixed);
        assert_eq!(l.frame(col), f(326.0, 64.0, 146.0, 84.0));
        assert_eq!(l.frame(label), f(340.0, 78.0, 118.0, 20.0));
        assert_eq!(l.frame(value), f(340.0, 102.0, 40.0, 20.0));
        assert_eq!(l.frame(unit).x, 385.0);
        // a longer value moves the unit
        l.set_text(value, "100.25");
        l.compute(root, 800.0, 480.0, &mut fixed);
        assert_eq!(l.frame(value).w, 60.0);
        assert_eq!(l.frame(unit).x, 405.0);
    }

    #[test]
    fn grid_cells_and_spans() {
        let mut l = Layout::new();
        let root = l.add(None, Kind::Box, Style::default());
        let gs = Style { gap: 10.0, ..Style::default() }.size(Dim::Px(320.0), Dim::Auto);
        let g = l.add(Some(root), Kind::Grid { columns: 3 }, gs);
        let a = l.add(Some(g), Kind::Box, Style::default().size(Dim::Auto, Dim::Px(40.0)));
        let bs = Style { cell: Some((1, 0, 2, 1)), ..Style::default() }.size(Dim::Auto, Dim::Px(40.0));
        let b = l.add(Some(g), Kind::Box, bs);
        let c = l.add(Some(g), Kind::Box, Style::default().size(Dim::Auto, Dim::Px(30.0)));
        l.compute(root, 800.0, 480.0, &mut fixed);
        assert_eq!(l.frame(a), f(0.0, 0.0, 100.0, 40.0));
        assert_eq!(l.frame(b), f(110.0, 0.0, 210.0, 40.0));
        assert_eq!(l.frame(c), f(0.0, 50.0, 100.0, 30.0));
        assert_eq!(l.frame(g).h, 80.0);
    }

    #[test]
    fn wrapped_and_limited_text_in_a_column() {
        let mut l = Layout::new();
        let root = l.add(None, Kind::Box, Style::default());
        let col = l.add(Some(root), Kind::Column, Style::default().size(Dim::Px(100.0), Dim::Auto));
        let wrap = TextStyle { text: "a".repeat(35), wrap: true, ..Default::default() };
        let t = l.add(Some(col), Kind::Text(wrap), Style::default());
        let cut = TextStyle { text: "b".repeat(35), wrap: true, lines: Some(2), ..Default::default() };
        let c = l.add(Some(col), Kind::Text(cut), Style::default());
        l.compute(root, 800.0, 480.0, &mut fixed);
        assert_eq!(l.frame(t), f(0.0, 0.0, 100.0, 80.0));
        assert_eq!(l.frame(c), f(0.0, 80.0, 100.0, 40.0));
    }
}
