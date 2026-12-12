use lower_base::simulation::{
    ai_benchmark::{play, Scenario},
    Team,
};
use serde::Serialize;

#[derive(Serialize)]
struct Summary<T> {
    wins: usize,
    losses: usize,
    draws: usize,
    games: usize,
    win_rate: f32,
    results: Vec<T>,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "--balance") {
        println!(
            "{}",
            serde_json::to_string_pretty(&lower_base::simulation::balance_benchmark::battles())
                .unwrap()
        );
        return;
    }
    if args.first().is_some_and(|arg| arg == "--traffic") {
        use lower_base::simulation::traffic_benchmark::{marches, mining_runs};
        let mining = mining_runs();
        for per_team in [1, 2, 3, 4, 6] {
            let runs: Vec<_> = mining.iter().filter(|r| r.collectors == per_team).collect();
            let delivered: usize = runs.iter().map(|r| r.deliveries[0] + r.deliveries[1]).sum();
            eprintln!(
                "{per_team} collectors per side: {:.2} deliveries each in 180s, fewest {}",
                delivered as f32 / (runs.len() * per_team * 2) as f32,
                runs.iter().map(|r| r.fewest_deliveries).min().unwrap_or(0)
            );
        }
        let marches = marches();
        for r in &marches {
            eprintln!(
                "{} {:?} x{}: {}/{} arrived after {:?}s",
                r.scenario, r.kind, r.units, r.arrived, r.units, r.seconds_until_all_arrived
            );
        }
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "mining": mining,
                "marches": marches,
            }))
            .unwrap()
        );
        return;
    }
    if args.first().is_some_and(|arg| arg == "--defense") {
        let runs = lower_base::simulation::defense_benchmark::runs();
        for r in &runs {
            eprintln!(
                "{} gun={}: defender {} (left {:.0}), attacker left {:.0} at {:.1}s",
                r.army,
                r.gun,
                if r.defender_holds { "holds" } else { "loses" },
                r.defender_value_left,
                r.attacker_value_left,
                r.seconds
            );
        }
        println!("{}", serde_json::to_string_pretty(&runs).unwrap());
        return;
    }
    let number = |i: usize, default: u32| -> u32 {
        args.get(i)
            .map(|s| s.parse().expect("expected an unsigned integer"))
            .unwrap_or(default)
    };
    if args.first().is_some_and(|arg| arg == "--depot") {
        let count = number(1, 16);
        let first = number(2, 0);
        let seconds = number(3, 360) as f32;
        let report = lower_base::simulation::depot_benchmark::run(count, first, seconds);
        eprintln!("=== Mining ROI (gross / net vs 0 depots) ===");
        for r in &report.roi {
            let be = r
                .break_even_seconds
                .map_or("never".into(), |s| format!("{s:.0}s"));
            let cols: Vec<_> = r
                .horizons
                .iter()
                .map(|h| format!("{}s:{:.0} ({:+.0})", h.seconds, h.gross_mined, h.net_profit))
                .collect();
            eprintln!(
                "  {}c {}d (break-even {:>5}): {}",
                r.collectors,
                r.depots,
                be,
                cols.join("  ")
            );
        }
        eprintln!("=== A/B Duels (Depots ON vs Depots OFF, {count} seeds x 2 sides) ===");
        for d in &report.duels {
            eprintln!(
                "  {:18}: {}/{} ({:.1}%), draws={}, avg_depots={:.2}, avg_s={:.1}s",
                d.bucket,
                d.depot_wins,
                d.games,
                d.win_rate * 100.0,
                d.draws,
                d.avg_depots_built,
                d.avg_seconds
            );
        }
        println!("{}", serde_json::to_string_pretty(&report).unwrap());
        return;
    }
    if args.first().is_some_and(|arg| arg == "--trucks") {
        let runs = lower_base::simulation::truck_benchmark::runs();
        for r in &runs {
            eprintln!(
                "{} {}: enemy lost {:.0}, friendly lost {:.0}, net {:.0}{}",
                r.scenario,
                r.addition,
                r.enemy_lost,
                r.friendly_lost,
                r.net,
                if r.exploded { "" } else { ", no blast" }
            );
        }
        println!("{}", serde_json::to_string_pretty(&runs).unwrap());
        return;
    }
    if args.first().is_some_and(|arg| arg == "--game-mode") {
        let game_mode = match args.get(1).map(String::as_str) {
            Some("standard") => lower_base::simulation::GameMode::Standard,
            Some("deathmatch") => lower_base::simulation::GameMode::Deathmatch,
            _ => panic!("--game-mode takes standard or deathmatch"),
        };
        let count = number(2, 8);
        let first = number(3, 0);
        let seconds = number(4, 600) as f32;
        let runs = lower_base::simulation::standard_benchmark::runs(
            first..first + count,
            seconds,
            game_mode,
        );
        for r in &runs {
            eprintln!(
                "{:?} seed {}: {:?} at {:.0}s, base complete {:?}, rebuilds {:?}",
                r.difficulty, r.seed, r.outcome, r.seconds, r.base_complete, r.rebuilds
            );
        }
        println!("{}", serde_json::to_string_pretty(&runs).unwrap());
        return;
    }
    if args.iter().any(|arg| arg == "--help") {
        println!("ai-bench [seed-count=12] [first-seed=0] [max-seconds=360] [standard|rush|balanced|stock|player-armor|interception|mixed-wave|tank-opening|all]\nstock: five original scenarios; player-armor: three recordings and four automated tank strategies; interception: an unopposed infantry wave; mixed-wave: two recordings and three mixed-army attacks; tank-opening: a recording and three armor-first infantry rushes; all: all twenty-two scenarios.\nai-bench --balance runs 72 equal-credit counter battles.\nai-bench --traffic measures collector deliveries and group movement under traffic.\nai-bench --trucks scores demolition-truck strikes and line defenses.\nai-bench --defense runs gun-backed defender duels against equal mirror armies.\nai-bench --game-mode standard|deathmatch [seed-count=8] [first-seed=0] [max-seconds=600] runs mirror demos at each difficulty.\nai-bench --standard-duel [seed-count=12] [first-seed=0] [max-seconds=600] pairs Standard Hard against its previous version on both sides.\nAll other runs use Deathmatch.\nPrints JSON; timeouts count as draws.");
        return;
    }
    let duel = args.first().is_some_and(|arg| arg == "--standard-duel");
    let offset = usize::from(duel);
    let count = number(offset, 12);
    let first = number(offset + 1, 0);
    let seconds = number(offset + 2, if duel { 600 } else { 360 });
    assert!(
        count > 0 && seconds > 0,
        "seed count and duration must be positive"
    );
    let seeds = first..first.checked_add(count).expect("seed range overflow");
    if duel {
        let mut results = Vec::new();
        for seed in seeds {
            for team in [Team::Player, Team::Enemy] {
                results.push(lower_base::simulation::standard_benchmark::duel(
                    seed,
                    team,
                    seconds as f32,
                ));
            }
        }
        print_summary(results, |r| r.hard_won);
        return;
    }
    let scenarios = match args.get(3).map(String::as_str).unwrap_or("standard") {
        "standard" => &Scenario::ALL[..1],
        "rush" => &Scenario::ALL[4..5],
        "balanced" => &Scenario::ALL[..4],
        "player-armor" => &Scenario::ALL[5..12],
        "interception" => &Scenario::ALL[12..13],
        "mixed-wave" => &Scenario::ALL[13..18],
        "tank-opening" => &Scenario::ALL[18..],
        "stock" => &Scenario::ALL[..5],
        "all" => &Scenario::ALL[..],
        _ => panic!(
            "scenario must be standard, rush, balanced, player-armor, interception, mixed-wave, tank-opening, stock or all"
        ),
    };
    let mut results = Vec::new();
    for seed in seeds {
        for &scenario in scenarios {
            for team in [Team::Player, Team::Enemy] {
                let result = play(seed, team, scenario, seconds as f32);
                eprintln!(
                    "seed {seed}, {scenario:?}, Hard {team:?}: {} at {:.1}s",
                    match result.hard_won {
                        Some(true) => "win",
                        Some(false) => "loss",
                        None => "draw",
                    },
                    result.seconds
                );
                results.push(result);
            }
        }
    }
    print_summary(results, |r| r.hard_won);
}

fn print_summary<T: Serialize>(results: Vec<T>, outcome: impl Fn(&T) -> Option<bool>) {
    let wins = results.iter().filter(|r| outcome(r) == Some(true)).count();
    let losses = results.iter().filter(|r| outcome(r) == Some(false)).count();
    println!(
        "{}",
        serde_json::to_string_pretty(&Summary {
            wins,
            losses,
            draws: results.len() - wins - losses,
            games: results.len(),
            win_rate: wins as f32 / results.len() as f32,
            results,
        })
        .unwrap()
    );
}
