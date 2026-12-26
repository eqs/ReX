use resvg::{usvg, tiny_skia};
use rex::*;

fn main() {
    let input = std::env::args()
        .skip(1)
        .next()
        .expect("must provide an argument!");

    let font = "rex-xits.otf";
    let output = "test.png";

    env_logger::init();
    let settings = RenderSettings::default()
        .font_size(96)
        .font_src(font)
        .debug(false);

    let svg_data: String = svg::render_to_string(&settings, &input).unwrap();
    let svg_data = svg_data.as_bytes();

    let tree = {
        let opt = usvg::Options {
            resources_dir: std::fs::canonicalize(&input)
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf())),
            ..usvg::Options::default()
        };

        let font_resolver = usvg::FontdbResolver::system();
        let resolvers = usvg::Resolvers {
            font: &font_resolver,
            ..usvg::Resolvers::default()
        };

        usvg::Tree::from_data(&svg_data, &opt, &resolvers).unwrap()
    };

    let pixmap_size = tree.size().to_int_size();
    let mut pixmap = tiny_skia::Pixmap::new(pixmap_size.width(), pixmap_size.height()).unwrap();
    resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());
    pixmap.save_png(&output).unwrap();
}
