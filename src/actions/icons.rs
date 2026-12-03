use roxmltree::{Document, Node, NodeType};

const SVG: &str = "http://www.w3.org/2000/svg";

/// Editor metadata that Inkscape and Illustrator exports carry, which browsers ignore.
const EDITOR_NAMESPACES: &[&str] = &[
    "http://www.inkscape.org/namespaces/inkscape",
    "http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd",
    "http://www.w3.org/1999/02/22-rdf-syntax-ns#",
    "http://purl.org/dc/elements/1.1/",
    "http://creativecommons.org/ns#",
    "http://ns.adobe.com/AdobeIllustrator/10.0/",
];

const DRAWING_ELEMENTS: &[&str] = &[
    "svg",
    "g",
    "defs",
    "symbol",
    "use",
    "title",
    "desc",
    "metadata",
    "style",
    "path",
    "rect",
    "circle",
    "ellipse",
    "line",
    "polyline",
    "polygon",
    "text",
    "tspan",
    "textPath",
    "linearGradient",
    "radialGradient",
    "stop",
    "pattern",
    "clipPath",
    "mask",
    "marker",
    "filter",
    "feBlend",
    "feColorMatrix",
    "feComponentTransfer",
    "feComposite",
    "feDropShadow",
    "feFlood",
    "feFuncA",
    "feFuncB",
    "feFuncG",
    "feFuncR",
    "feGaussianBlur",
    "feMerge",
    "feMergeNode",
    "feMorphology",
    "feOffset",
];

/// Whether the bytes are an SVG made only of drawing markup. Icons are served from the app's own origin,
/// so an SVG with scripts, event handlers, embedded HTML or links to other files would run as the app.
pub fn is_safe_svg(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let Ok(document) = Document::parse(text) else {
        return false;
    };
    let root = document.root_element();

    root.tag_name().name() == "svg"
        && root.tag_name().namespace() == Some(SVG)
        && document.descendants().all(is_safe_node)
}

fn is_safe_node(node: Node) -> bool {
    match node.node_type() {
        NodeType::Root | NodeType::Comment => true,
        NodeType::PI => false,
        NodeType::Text => node.text().is_none_or(stays_inside),
        NodeType::Element => is_safe_element(node),
    }
}

fn is_safe_element(node: Node) -> bool {
    let tag = node.tag_name();
    let allowed = match tag.namespace() {
        Some(SVG) => DRAWING_ELEMENTS.contains(&tag.name()),
        Some(namespace) => EDITOR_NAMESPACES.contains(&namespace),
        None => false,
    };

    allowed
        && node.attributes().all(|attribute| {
            let name = attribute.name().to_ascii_lowercase();
            let value = attribute.value();

            !name.starts_with("on") && (name != "href" || value.starts_with('#')) && stays_inside(value)
        })
}

/// Rejects values that run code or load other files: `javascript:` URLs, CSS imports and `url()`s that don't
/// point at an element in the same SVG.
fn stays_inside(value: &str) -> bool {
    let value: String = value
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase();

    !value.contains("javascript:")
        && !value.contains("@import")
        && value
            .split("url(")
            .skip(1)
            .all(|target| target.trim_start_matches(['"', '\'']).starts_with('#'))
}
