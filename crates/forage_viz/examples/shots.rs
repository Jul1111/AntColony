use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
};
use forage_viz::{
    config::*, experiments::Experiments, menu::*, simulation::*, traffic::GroundLayer, ui::*,
};
#[derive(Resource)]
struct T(Handle<Image>, String, usize, u32);
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut c = AppConfig::embedded().unwrap();
    c.theme.palette = a[4].clone();
    c.simulation.seed = Some(1);
    c.simulation.speed = 120.;
    c.settings.file = format!("{}/none.toml", a[1]).into();
    let (w, h): (f32, f32) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    c.window.width = w;
    c.window.height = h;
    let mut app = forage_viz::build_app(c).unwrap();
    app.insert_resource(bevy::winit::WinitSettings::continuous());
    let i = Image::new_target_texture(
        w as u32,
        h as u32,
        bevy::render::render_resource::TextureFormat::Bgra8UnormSrgb,
        None,
    );
    let i = app.world_mut().resource_mut::<Assets<Image>>().add(i);
    app.insert_resource(T(i, a[1].clone(), 0, 0))
        .add_systems(PreUpdate, run);
    app.add_observer(
        |on: On<Add<forage_viz::scene::MainCamera>>, t: Res<T>, mut c: Commands| {
            c.entity(on.entity)
                .insert(bevy::camera::RenderTarget::Image(t.0.clone().into()));
        },
    );
    app.run();
}
fn run(
    mut t: ResMut<T>,
    mut c: Commands,
    mut m: ResMut<Menu>,
    mut hud: ResMut<HudState>,
    mut g: ResMut<GroundLayer>,
    e: Res<Experiments>,
    sim: Res<Sim>,
    mut req: MessageWriter<MenuRequest>,
    mut exit: MessageWriter<AppExit>,
) {
    if sim.time() < 900. && t.2 != 1 && t.2 != 3 {
        return;
    }
    if t.3 == 0 {
        match t.2 {
            0 => m.page = Page::Experiments,
            1 => m.page = Page::Maps,
            2 => {
                m.page = Page::Root;
                m.screen = Screen::Playing;
                hud.drawer_open = true;
                hud.tab = DrawerTab::Look;
                *g = GroundLayer::ALL[1];
            }
            3 => {
                req.write(MenuRequest::Leave(Leave::Replay(e.0[0].name.clone())));
            }
            4 => {
                hud.drawer_open = false;
            }
            _ => {
                exit.write(AppExit::Success);
                return;
            }
        }
    }
    t.3 += 1;
    if t.3 == 150 {
        let p = format!("{}/{}.png", t.1, t.2);
        c.spawn(Screenshot::image(t.0.clone()))
            .observe(move |s: On<ScreenshotCaptured>| {
                s.image
                    .clone()
                    .try_into_dynamic()
                    .unwrap()
                    .to_rgb8()
                    .save(&p)
                    .unwrap();
            });
    }
    if t.3 > 160 {
        t.3 = 0;
        t.2 += 1;
    }
}
