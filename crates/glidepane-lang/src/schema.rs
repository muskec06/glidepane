//! The language's tables: elements, properties, functions, keywords. The
//! checks use them and `schema_json()` prints them, so documentation for
//! agents and the parser cannot disagree (docs/ui-language-v0.md §13).

use crate::error::json_str;

/// (name, value, default, meaning)
pub type Prop = (&'static str, &'static str, &'static str, &'static str);

/// Properties every element and component instance has.
pub const COMMON: &[Prop] = &[
    ("at", "x, y", "0, 0", "position in the parent (not inside row, column, grid)"),
    ("size", "w, h", "natural size", "width and height; `fill` reaches the parent's edge"),
    ("w", "length | fill", "natural", "width"),
    ("h", "length | fill", "natural", "height"),
    ("visible", "bool", "true", "hidden elements take no input"),
    ("input", "bool", "true", "false: drawn, but takes no pointer input (disabled controls)"),
    ("layer", "overlay", "none", "overlay: drawn above the screen and outside parent clips; takes the pointer first"),
    ("focusable", "bool", "false", "takes keyboard focus (Tab, click); Enter and Space then click it"),
    ("hold", "duration", "600ms", "how long a press lasts before `on hold` runs"),
    ("keep_focus", "bool", "false", "a press on it leaves the keyboard focus where it is (on-screen keys)"),
    ("grow", "float", "0", "share of free space in a row or column"),
    ("cell", "column, row [, columns, rows]", "next free cell", "place in a grid"),
    ("enter", "fade d | slide dx dy d | scale s d, ...", "none", "transition when created by if/repeat"),
    ("leave", "fade d | slide dx dy d | scale s d, ...", "none", "transition when removed by if/repeat"),
];

const LAYOUT: &[Prop] = &[
    ("gap", "length", "0", "space between children"),
    ("padding", "all | v h | top right bottom left", "0", "inner space"),
    ("align", "start|center|end|fill [start|center|end|fill]", "start fill", "main and cross axis alignment"),
];

/// (element, positional argument, properties)
pub const ELEMENTS: &[(&str, &str, &[Prop])] = &[
    (
        "group",
        "",
        &[
            ("opacity", "float 0..1", "1", "opacity of the group and its children"),
            ("clip", "bool", "false", "clip children to the box"),
            ("rotate", "angle", "0deg", "rotation around origin"),
            ("scale", "float", "1", "scale around origin"),
            ("origin", "x, y", "center", "rotation and scale origin"),
            ("blur", "length", "0", "blur radius of the group's drawing"),
        ],
    ),
    (
        "rect",
        "",
        &[
            ("fill", "brush", "transparent", "background"),
            ("radius", "length", "0", "corner radius"),
            ("border", "width color", "none", "border"),
            ("shadow", "dx dy blur color", "none", "drop shadow"),
        ],
    ),
    (
        "text",
        "string",
        &[
            ("color", "brush", "$text", "text color"),
            ("font", "size [weight] [family]", "14 400 $family", "font size, weight and family"),
            ("align", "start|center|end [top|center|bottom]", "start top", "alignment in the box"),
            ("wrap", "bool", "false", "wrap at the box width"),
            ("lines", "int", "unlimited", "maximum lines; the last one ends with an ellipsis"),
        ],
    ),
    (
        "scroll",
        "",
        &[
            ("axis", "vertical|horizontal", "vertical", "scroll direction"),
            ("thumb", "bool", "true", "a thin thumb while scrolling"),
        ],
    ),
    (
        "field",
        "string",
        &[
            ("color", "brush", "$text", "text color"),
            ("font", "size [weight] [family]", "14 400 $family", "font size, weight and family"),
            ("placeholder", "string", "\"\"", "shown in $dim while the text is empty"),
            ("secret", "bool", "false", "a dot for each character, and no copy or cut (passwords)"),
            ("caret", "color", "$accent", "caret color"),
            ("selection", "color", "$accent at 35 %", "background of selected text"),
        ],
    ),
    (
        "path",
        "",
        &[
            ("d", "path", "none", "the shape: arc, line, polyline, plot, plot_area, svg"),
            ("fill", "brush", "none", "fill"),
            ("stroke", "width brush [round|butt|square]", "none", "outline"),
        ],
    ),
    (
        "image",
        "PNG or JPEG file path, or \"@name\" (an app image)",
        &[("fit", "contain|cover|fill", "contain", "how the image fills the box")],
    ),
    ("row", "", LAYOUT),
    ("column", "", LAYOUT),
    (
        "grid",
        "",
        &[
            ("columns", "int", "1", "number of columns"),
            ("rows", "int", "auto", "number of rows"),
            ("gap", "length", "0", "space between cells"),
            ("padding", "all | v h | top right bottom left", "0", "inner space"),
        ],
    ),
];

/// The screen's own properties (besides COMMON's size).
pub const SCREEN: &[Prop] = &[("fill", "brush", "$bg", "background"), ("size", "w, h", "required", "screen size")];

pub const LAYOUTS: [&str; 3] = ["row", "column", "grid"];

/// (name, min args, max args, result, meaning)
pub const FUNCTIONS: &[(&str, usize, usize, &str, &str)] = &[
    ("round", 1, 1, "float", "nearest integer"),
    ("floor", 1, 1, "float", "round down"),
    ("ceil", 1, 1, "float", "round up"),
    ("abs", 1, 1, "float", "absolute value"),
    ("min", 1, 8, "float", "smallest argument, or smallest item of one list (0 for an empty list)"),
    ("max", 1, 8, "float", "largest argument, or largest item of one list (0 for an empty list)"),
    ("sum", 1, 1, "float", "sum(list): the items added up"),
    ("avg", 1, 1, "float", "avg(list): the mean of the items (0 for an empty list)"),
    ("clamp", 3, 3, "float", "clamp(v, lo, hi)"),
    ("sin", 1, 1, "float", "sine of an angle"),
    ("cos", 1, 1, "float", "cosine of an angle"),
    ("len", 1, 1, "int", "length of a list or string"),
    ("find", 2, 2, "int", "find(list, value): index of the first equal item, -1 if none"),
    ("loop", 1, 1, "float", "0 to 1 every given duration, repeating (redraws every frame while used)"),
    ("darker", 2, 2, "color", "darker(color, 25%)"),
    ("lighter", 2, 2, "color", "lighter(color, 25%)"),
    ("mix", 3, 3, "color", "mix(a, b, 0.5)"),
    ("alpha", 2, 2, "color", "alpha(color, 0.5)"),
    ("linear", 3, 16, "brush", "linear(angle, color, color, ...)"),
    ("radial", 2, 16, "brush", "radial(color, color, ...)"),
    ("arc", 5, 5, "path", "arc(cx, cy, r, from, to)"),
    ("line", 2, 2, "path", "line(p, q)"),
    ("polar", 4, 4, "point", "polar(cx, cy, r, angle)"),
    ("polyline", 1, 1, "path", "polyline(points)"),
    ("plot", 3, 5, "path", "plot(values, w, h [, min, max]): a line through the values (min 0, max 1)"),
    ("plot_area", 3, 5, "path", "plot_area(values, w, h [, min, max]): the area under plot"),
    ("svg", 1, 1, "path", "svg(\"M0 0 L10 10\")"),
    ("icon", 1, 1, "path", "icon(\"power\"): a built-in Lucide icon on a 24 x 24 grid, drawn with a 2 px stroke"),
];

/// Words that are values (`stroke: 2 $accent round`, `align: center`).
pub const KEYWORDS: &[&str] = &[
    "fill",
    "start",
    "center",
    "end",
    "top",
    "bottom",
    "round",
    "butt",
    "square",
    "contain",
    "cover",
    "transparent",
    "fade",
    "slide",
    "scale",
    "delay",
    "overlay",
    "vertical",
    "horizontal",
    "snappy",
    "bouncy",
    "smooth",
];

/// Names every expression can read.
pub const BUILTIN_NAMES: &[&str] = &["parent", "root", "w", "h", "pressed", "hovered", "focused"];

pub const EVENTS: &[&str] =
    &["click", "press", "release", "hold", "hover", "leave", "drag", "key", "focus", "blur", "outside"];
pub const EASINGS: &[&str] = &["linear", "ease-in", "ease-out", "ease-in-out"];
pub const SPRINGS: &[&str] = &["snappy", "bouncy", "smooth"];

/// Properties of an element: its own and the common ones.
pub fn element_props(element: &str) -> Option<impl Iterator<Item = &'static Prop>> {
    ELEMENTS.iter().find(|e| e.0 == element).map(|e| e.2.iter().chain(COMMON))
}

pub fn function(name: &str) -> Option<(usize, usize)> {
    FUNCTIONS.iter().find(|f| f.0 == name).map(|f| (f.1, f.2))
}

fn props_json(props: &[Prop]) -> String {
    let items: Vec<String> = props
        .iter()
        .map(|(n, v, d, m)| {
            format!(
                "{{\"name\":{},\"value\":{},\"default\":{},\"meaning\":{}}}",
                json_str(n),
                json_str(v),
                json_str(d),
                json_str(m)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

fn words(w: &[&str]) -> String {
    format!("[{}]", w.iter().map(|s| json_str(s)).collect::<Vec<_>>().join(","))
}

/// The whole language as JSON (elements, properties, functions, keywords).
pub fn schema_json() -> String {
    let elements: Vec<String> = ELEMENTS
        .iter()
        .map(|(n, arg, props)| {
            format!(
                "{{\"name\":{},\"argument\":{},\"children\":{},\"properties\":{}}}",
                json_str(n),
                json_str(arg),
                !matches!(*n, "text" | "field" | "path" | "image"),
                props_json(props)
            )
        })
        .collect();
    let functions: Vec<String> = FUNCTIONS
        .iter()
        .map(|(n, lo, hi, r, m)| {
            format!(
                "{{\"name\":{},\"min_args\":{lo},\"max_args\":{hi},\"returns\":{},\"meaning\":{}}}",
                json_str(n),
                json_str(r),
                json_str(m)
            )
        })
        .collect();
    format!(
        concat!(
            "{{\"language\":\"glidepane-ui\",\"version\":\"0\",\"extension\":\".gp\",",
            "\"spec\":\"docs/ui-language-v0.md\",\"elements\":[{}],\"common_properties\":{},",
            "\"screen_properties\":{},\"control\":[\"repeat\",\"if\"],",
            "\"statements\":[\"emit name\",\"emit name(value)\",\"name = value\",\"key value\"],\"functions\":[{}],",
            "\"keywords\":{},\"builtin_names\":{},\"events\":{},\"easings\":{},\"springs\":{},",
            "\"types\":[\"float\",\"int\",\"bool\",\"string\",\"color\",\"brush\",\"angle\",\"duration\",\"path\",\"list<T>\"],",
            "\"units\":[\"deg\",\"ms\",\"s\",\"%\"]}}"
        ),
        elements.join(","),
        props_json(COMMON),
        props_json(SCREEN),
        functions.join(","),
        words(KEYWORDS),
        words(BUILTIN_NAMES),
        words(EVENTS),
        words(EASINGS),
        words(SPRINGS)
    )
}
