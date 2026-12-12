//! Paired Standard Hard duels and same-difficulty demos in either game mode.
//! Measures how quickly each side completes its base (Standard), whether
//! matches resolve, and which side wins: mirrors should not favor a side.
use super::*;

#[derive(Serialize)]
pub struct StandardRun {
    pub seed: u32,
    pub difficulty: Difficulty,
    pub outcome: Outcome,
    pub seconds: f32,
    /// Seconds until each side (player, enemy) first had all three site
    /// structures finished, if it ever did.
    pub base_complete: [Option<f32>; 2],
    pub rebuilds: [usize; 2],
}

pub fn runs(
    seeds: std::ops::Range<u32>,
    max_seconds: f32,
    game_mode: GameMode,
) -> Vec<StandardRun> {
    let mut runs = Vec::new();
    for difficulty in [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard] {
        for seed in seeds.clone() {
            runs.push(play(seed, difficulty, max_seconds, game_mode));
        }
    }
    runs
}

fn play(seed: u32, difficulty: Difficulty, max_seconds: f32, game_mode: GameMode) -> StandardRun {
    let mut game = Game::demo_with_options(seed, difficulty, game_mode);
    let mut base_complete = [None; 2];
    let mut seen: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
    while game.outcome == Outcome::Playing && game.time < max_seconds {
        game.update(0.05);
        for (i, team) in [Team::Player, Team::Enemy].into_iter().enumerate() {
            if base_complete[i].is_none()
                && BuildingKind::SITE_STRUCTURES
                    .iter()
                    .all(|&kind| game.alive_building(team, kind))
            {
                base_complete[i] = Some(game.time);
            }
            for b in game
                .buildings
                .iter()
                .filter(|b| b.team == team && BuildingKind::SITE_STRUCTURES.contains(&b.kind))
            {
                if !seen[i].contains(&b.id) {
                    seen[i].push(b.id);
                }
            }
        }
    }
    StandardRun {
        seed,
        difficulty,
        outcome: game.outcome,
        seconds: game.time,
        base_complete,
        rebuilds: seen.map(|ids| ids.len().saturating_sub(3)),
    }
}

#[derive(Serialize)]
pub struct StandardDuel {
    pub seed: u32,
    pub hard_team: Team,
    pub hard_won: Option<bool>,
    pub seconds: f32,
    planned_opening: ai::StandardOpening,
    opponent_opening: ai::StandardOpening,
}

/// Run through the normal demo scheduler, with the original Standard Hard
/// decisions (50fa842) on the opposite side. Both teams keep their map RNG.
pub fn duel(seed: u32, hard_team: Team, max_seconds: f32) -> StandardDuel {
    let mut game = Game::demo_with_options(seed, Difficulty::Hard, GameMode::Standard);
    let us = usize::from(hard_team == Team::Enemy);
    game.hard_commanders[1 - us].legacy_standard = true;
    while game.outcome == Outcome::Playing && game.time < max_seconds {
        game.update(0.05);
    }
    StandardDuel {
        seed,
        hard_team,
        hard_won: match game.outcome {
            Outcome::Playing => None,
            Outcome::Victory => Some(hard_team == Team::Player),
            Outcome::Defeat => Some(hard_team == Team::Enemy),
        },
        seconds: game.time,
        planned_opening: game.hard_commanders[us].opening,
        opponent_opening: game.hard_commanders[1 - us].opening,
    }
}
