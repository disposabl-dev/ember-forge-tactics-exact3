use exact_game_core::{Player, Read};
use exact_game_scenario::{Condition, ConditionValue, Expect, PlayerStart, Scenario, Start, Step, ViewStart};
use ember_forge_tactics_exact3::{Args, Knight, TheGame, IDENTITY, SEED};

fn start() -> Start {
    Start::new(&Args::default(), SEED, IDENTITY)
        .player(PlayerStart::new(Player(0), &["left", "right", "up", "down", "strike"]))
        .view(ViewStart::new(0, 640.0, 360.0, 1.0))
}

fn cleared_floor_1(read: &Read) -> ConditionValue {
    let k = read.query::<&Knight>().iter().next().map(|(_, k)| *k).expect("knight");
    ConditionValue::new(k.floor == 2 && k.gold == 120, format!("floor={}, gold={}", k.floor, k.gold))
}

pub fn drive() -> Scenario {
    Scenario::new("knight advances and clears floor 1 sentinel", start())
        .step(Step::press(Player(0), "right"))
        .step(Step::press(Player(0), "right"))
        .step(Step::press(Player(0), "strike"))
        .step(Step::press(Player(0), "strike"))
        .step(Step::save_load())
        .step(Step::advance(4))
}

#[test]
fn two_strikes_defeat_sentinel_and_advance_floor() {
    drive()
        .expect(Expect::world(Condition::new("floor 2 reached", cleared_floor_1)))
        .run::<TheGame>()
        .assert();
}
