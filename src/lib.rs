//! Ember Forge Tactics (Exact 3 Edition): 2D deterministic grid dungeon roguelike.
//! Step across a 7x5 basalt dungeon grid (WASD/Arrows) and strike forge sentinels (Space).
#![forbid(unsafe_code)]

use exact_game_2d::Shape;
use exact_game_core::math::{Pose, Vec2, Vec3};
use exact_game_core::*;
use exact_game_render_core::Place;
use exact_game_web::{Renderer, WebGame};

pub const IDENTITY: Identity = Identity {
    logic: 0x0e0f_f009_0004_0001,
    content: 1,
};

pub const SEED: u64 = 5004;

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Args {
    pub paused: bool,
    pub attack: u8,
}

impl Default for Args {
    fn default() -> Self {
        Self { paused: false, attack: 10 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Data)]
pub struct Knight {
    pub gx: i8,
    pub gy: i8,
    pub hp: u16,
    pub gold: u32,
    pub floor: u16,
    pub sentinel_hp: u16,
    pub turns: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Data)]
pub struct FloorCleared {
    pub floor: u16,
    pub gold: u32,
}

components! {
    saved: [Knight],
}

pub struct TheGame;

impl Game for TheGame {
    type Args = Args;

    fn registration() -> Registration {
        Registration::new()
            .hz(60)
            .pause("paused")
            .list(list())
            .list(exact_game_2d::list())
            .list(exact_game_render_core::list())
    }

    fn setup(world: &mut World, _: &Args) {
        world.spawn((
            Knight { gx: -2, gy: 0, hp: 100, gold: 0, floor: 1, sentinel_hp: 20, turns: 0 },
            Transform(Pose { translation: Vec3::new(-1.4, 0.0, 0.0), ..Pose::IDENTITY }),
        ));
    }

    fn tick(world: &mut World, input: &Input, args: &Args) {
        let player = input.player(Player(0));
        let step_x = i8::from(player.pressed("right")) - i8::from(player.pressed("left"));
        let step_y = i8::from(player.pressed("up")) - i8::from(player.pressed("down"));
        let strike = player.pressed("strike");
        if step_x == 0 && step_y == 0 && !strike {
            return;
        }

        let found = {
            let mut q = world.query::<&Knight>();
            q.iter().next().map(|(e, k)| (e, *k))
        };
        let Some((entity, was)) = found else { return };

        let gx = (was.gx + step_x).clamp(-3, 3);
        let gy = (was.gy + step_y).clamp(-2, 2);
        let mut sentinel_hp = was.sentinel_hp;
        let mut gold = was.gold;
        let mut floor = was.floor;

        if strike {
            sentinel_hp = sentinel_hp.saturating_sub(u16::from(args.attack));
            if sentinel_hp == 0 {
                gold = gold.saturating_add(120 * u32::from(floor));
                floor = floor.saturating_add(1);
                sentinel_hp = 15 + floor * 5;
                world.emit("floor_cleared", FloorCleared { floor, gold });
            }
        }

        let next = Knight { gx, gy, hp: was.hp, gold, floor, sentinel_hp, turns: was.turns + 1 };
        *world.require_mut::<Knight>(entity) = next;
        let t = &mut world.require_mut::<Transform>(entity).0.translation;
        t.x = f32::from(next.gx) * 0.7;
        t.y = f32::from(next.gy) * 0.7;
    }

    fn view(read: &Read, view: &mut ViewTick) {
        let [w, h] = view.size_pixels();
        let aspect = w.max(1) as f32 / h.max(1) as f32;
        let height = (6.2 / aspect).max(4.6);
        view.camera(Camera::new(Pose::IDENTITY, Lens::orthographic(height)));

        let obsidian = [22, 18, 26, 255];
        let tile_a = [42, 36, 48, 255];
        let tile_b = [52, 44, 58, 255];
        let ember = [245, 118, 34, 255];
        let gold = [250, 204, 21, 255];
        let steel = [226, 232, 240, 255];

        let field = Vec2::new(height * aspect, height) * 0.5;
        view.instance("bg").look(Shape::rounded_box(field, 0.0, obsidian).layer(-2));

        for gx in -3..=3 {
            for gy in -2..=2 {
                let col = if (gx + gy) % 2 == 0 { tile_a } else { tile_b };
                view.instance(&format!("tile-{gx}-{gy}"))
                    .look(Place(Pose { translation: Vec3::new(gx as f32 * 0.7, gy as f32 * 0.7, 0.0), ..Pose::IDENTITY }))
                    .look(Shape::rounded_box(Vec2::new(0.31, 0.31), 0.05, col).layer(-1));
            }
        }

        view.instance("sentinel")
            .look(Place(Pose { translation: Vec3::new(1.4, 0.0, 0.0), ..Pose::IDENTITY }))
            .look(Shape::rounded_box(Vec2::new(0.24, 0.24), 0.06, ember).outline(0.04, gold).layer(2));

        read.query::<&Knight>().for_each_entity(|entity, _| {
            view.look(entity, Shape::circle(0.25, steel).outline(0.05, gold).layer(3));
        });
    }
}

impl WebGame for TheGame {
    fn producers(renderer: &mut Renderer) {
        let atlas = exact_game_2d::Atlas::flat(1, 1, &[[255; 4]]);
        renderer.add(exact_game_2d::Sprites::new(atlas).shapes());
    }
    fn identity() -> Identity { IDENTITY }
}

#[cfg(target_arch = "wasm32")]
exact_game_web::export!(TheGame);

#[cfg(not(target_arch = "wasm32"))]
pub fn bindings() -> exact_game_native::Bindings {
    let mut bindings = exact_game_native::Bindings::new();
    for (action, key) in [
        ("left", "ArrowLeft"), ("left", "KeyA"),
        ("right", "ArrowRight"), ("right", "KeyD"),
        ("up", "ArrowUp"), ("up", "KeyW"),
        ("down", "ArrowDown"), ("down", "KeyS"),
        ("strike", "Space"),
    ] {
        bindings.bind_action(Player(0), action, key).expect("distinct keys");
    }
    bindings
}
