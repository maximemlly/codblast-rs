use quad_storage::STORAGE;

// v2: the new pieces made older high scores incomparable.
const HIGH: &str = "codblast_highscore_v2";
const GAMES: &str = "codblast_games_played";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub high_score: u32,
    pub games_played: u32,
}

impl Stats {
    pub fn load() -> Self {
        let s = STORAGE.lock().unwrap();
        let num = |k| s.get(k).and_then(|v| v.parse().ok()).unwrap_or(0);
        Self {
            high_score: num(HIGH),
            games_played: num(GAMES),
        }
    }

    fn save(&self) {
        let mut s = STORAGE.lock().unwrap();
        s.set(HIGH, &self.high_score.to_string());
        s.set(GAMES, &self.games_played.to_string());
    }

    /// Pure bookkeeping; returns true on a new high score.
    pub fn apply(&mut self, score: u32) -> bool {
        self.games_played += 1;
        let record = score > self.high_score;
        self.high_score = self.high_score.max(score);
        record
    }

    pub fn record_game(&mut self, score: u32) -> bool {
        let record = self.apply(score);
        self.save();
        record
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_tracks_record_and_count() {
        let mut s = Stats::default();
        assert!(s.apply(100));
        assert!(!s.apply(50));
        assert!(!s.apply(100)); // equal is not a record
        assert_eq!(
            s,
            Stats {
                high_score: 100,
                games_played: 3
            }
        );
    }
}
