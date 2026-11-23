//! TEMPORARY screenshot helper (not part of the library API).
//!
//! Renders the same SVG plot output that the egui GUI draws (`flowers::plot`)
//! and rasterises it to PNG via `flowers::raster`, so the rendered plots can be
//! inspected as screenshots without a display server.

use flowers::fcs::{FcsFile, FcsParser};
use flowers::gating::Gate;
use flowers::plot::{
    AxisScale, DensityMap, OverlayLabel, PlotOverlay, PlotStyle, dot_plot_svg,
    dot_plot_svg_density, histogram_svg,
};
use flowers::raster;
use ndarray::Array2;
use std::path::Path;

fn load_data(path: &str) -> Array2<f32> {
    let bytes = std::fs::read(path).unwrap();
    let fcs: FcsFile = FcsParser::parse_bytes(&bytes).unwrap();
    fcs.data.clone()
}

fn save(svg: &str, path: &str, w: u32, h: u32) -> String {
    let fmt = raster::save_svg_as_image(svg, Path::new(path), w, h, 2.0).unwrap();
    format!("saved {path} as {fmt:?}")
}

fn main() {
    std::fs::create_dir_all("/tmp/flowers_shots").unwrap();
    let data = load_data("data/D1_WT.fcs");
    let style = PlotStyle::default();

    // Plain linear scatter: FSC-H vs FITC-H.
    let svg = dot_plot_svg(&data, 0, 2, "FSC-H", "FITC-H", &[], None, None, &[], &style);
    println!(
        "{}",
        save(
            &svg,
            "/tmp/flowers_shots/01_scatter_fsc_fitc_linear.png",
            style.width,
            style.height
        )
    );

    // Plain linear scatter: FITC-H vs PE-H.
    let svg = dot_plot_svg(&data, 2, 3, "FITC-H", "PE-H", &[], None, None, &[], &style);
    println!(
        "{}",
        save(
            &svg,
            "/tmp/flowers_shots/02_scatter_fitc_pe_linear.png",
            style.width,
            style.height
        )
    );

    // Gradient pseudocolour (built-in rainbow ramp via PlotStyle.gradient).
    let mut style = style.clone();
    style.gradient = true;
    style.point_opacity = 0.55;
    let svg = dot_plot_svg(&data, 2, 3, "FITC-H", "PE-H", &[], None, None, &[], &style);
    println!(
        "{}",
        save(
            &svg,
            "/tmp/flowers_shots/03_scatter_fitc_pe_rainbow_gradient.png",
            style.width,
            style.height
        )
    );

    // Density-map based pseudocolour / zebra with explicit maps.
    for (_idx, (map, bands, file)) in [
        (
            0usize,
            (
                DensityMap::Rainbow,
                4usize,
                "04_scatter_fitc_pe_rainbow_density.png",
            ),
        ),
        (
            1,
            (DensityMap::Zebra, 5, "05_scatter_fitc_pe_zebra_density.png"),
        ),
        (
            2,
            (DensityMap::Jet, 4, "06_scatter_fitc_pe_jet_density.png"),
        ),
        (
            3,
            (
                DensityMap::Viridis,
                6,
                "07_scatter_fitc_pe_viridis_density.png",
            ),
        ),
        (
            4,
            (
                DensityMap::Greyscale,
                4,
                "08_scatter_fitc_pe_greyscale_density.png",
            ),
        ),
    ]
    .into_iter()
    {
        let svg = dot_plot_svg_density(
            &data,
            2,
            3,
            "FITC-H",
            "PE-H",
            &[],
            None,
            None,
            &[],
            &style,
            &map,
            bands,
        );
        println!(
            "{}",
            save(
                &svg,
                &format!("/tmp/flowers_shots/{file}"),
                style.width,
                style.height
            )
        );
    }

    // Log-scaled scatter.
    let style = PlotStyle {
        x_scale: AxisScale::Log,
        y_scale: AxisScale::Log,
        ..PlotStyle::default()
    };
    let svg = dot_plot_svg(&data, 0, 2, "FSC-H", "FITC-H", &[], None, None, &[], &style);
    println!(
        "{}",
        save(
            &svg,
            "/tmp/flowers_shots/09_scatter_fsc_fitc_log.png",
            style.width,
            style.height
        )
    );

    // Histogram.
    let svg = histogram_svg(
        &data,
        2,
        "FITC-H",
        "Count",
        &[],
        None,
        60,
        &PlotStyle::default(),
    );
    println!(
        "{}",
        save(&svg, "/tmp/flowers_shots/10_histogram_fitc.png", 640, 420)
    );

    // Scatter with a gate overlay (FITC vs PE gate).
    let gate = flowers::gating::RectangularGate::new(2, 3, 0.0, 5000.0, 0.0, 5000.0);
    let indices = gate.filter(&data);
    let _ = indices.len();
    let overlay = PlotOverlay {
        points: vec![[0.0, 0.0], [5000.0, 0.0], [5000.0, 5000.0], [0.0, 5000.0]],
        stroke: "#d62728".to_string(),
        fill: Some("#d62728".to_string()),
        closed: true,
        label: Some(OverlayLabel {
            text: "FITC+ PE+".to_string(),
            position: [2500.0, 2500.0],
            color: "#d62728".to_string(),
            size: 14.0,
        }),
        dashed: false,
    };
    let svg = dot_plot_svg(
        &data,
        2,
        3,
        "FITC-H",
        "PE-H",
        &[],
        None,
        None,
        &[overlay],
        &PlotStyle::default(),
    );
    println!(
        "{}",
        save(
            &svg,
            "/tmp/flowers_shots/11_scatter_fitc_pe_gate.png",
            640,
            480
        )
    );
}
