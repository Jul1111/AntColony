//! Zoom and pan helpers, and how the camera frames a zoomed view.

use bevy::prelude::*;
use forage_viz::scene::{fit_world, frame_view};
use forage_viz::view::{clamp_center, zoom_about, CameraView};

const WORLD: Vec2 = Vec2::new(400.0, 200.0);

#[test]
fn zoom_one_keeps_the_world_centred() {
    assert_eq!(clamp_center(Vec2::new(0.0, 0.0), 1.0, WORLD), WORLD / 2.0);
    assert_eq!(
        clamp_center(Vec2::new(390.0, 10.0), 1.0, WORLD),
        WORLD / 2.0
    );
}

#[test]
fn zoomed_view_stays_inside_the_world() {
    // At zoom 4 the view spans a quarter of the world: its centre can go from
    // 1/8 to 7/8 of each side.
    let clamped = clamp_center(Vec2::new(-50.0, 500.0), 4.0, WORLD);
    assert_eq!(clamped, Vec2::new(50.0, 175.0));
    let inside = Vec2::new(120.0, 80.0);
    assert_eq!(clamp_center(inside, 4.0, WORLD), inside);
}

#[test]
fn zooming_keeps_the_anchor_in_place() {
    let (center, anchor) = (Vec2::new(200.0, 100.0), Vec2::new(300.0, 150.0));
    let next = zoom_about(center, anchor, 1.0, 2.0);
    // The anchor was 100 units right of the centre; at twice the zoom, it must
    // still show at the same screen spot, i.e. 50 world units right of it.
    assert_eq!(anchor - next, Vec2::new(50.0, 25.0));
    assert_eq!(zoom_about(center, anchor, 2.0, 2.0), center);
}

#[test]
fn framing_a_zoomed_view_divides_the_scale() {
    let window = Vec2::new(1200.0, 800.0);
    let center = Vec2::new(100.0, 60.0);
    let (_, fit_scale) = fit_world(window, 20.0, WORLD);
    let (translation, scale) = frame_view(window, 20.0, WORLD, 4.0, center);
    assert!((scale - fit_scale / 4.0).abs() < 1e-6);
    assert_eq!(translation, center);
}

#[test]
fn fit_view_frames_the_whole_world() {
    let view = CameraView::fit(WORLD);
    assert_eq!((view.zoom, view.target_zoom), (1.0, 1.0));
    assert_eq!(view.center, WORLD / 2.0);
}
