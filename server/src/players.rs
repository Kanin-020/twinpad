//! Reparto de jugadores de `multigamepad:false` (SPEC-006 R16, CR-174).
//!
//! Cada sesión recibe un jugador estable por `game_id`: el primer hueco libre
//! de 1..=10. El hueco se libera al terminar la sesión o al cambiar de juego,
//! de modo que un teléfono que se reconecta puede reutilizarlo.

use std::collections::HashMap;
use std::sync::Mutex;

use twinpad_core::SessionId;
use twinpad_core::input::MAX_PLAYERS;

#[derive(Default)]
pub struct PlayerRoster {
    assignments: Mutex<HashMap<String, Vec<(SessionId, u8)>>>,
}

impl PlayerRoster {
    pub fn new() -> Self {
        Self::default()
    }

    /// Asigna el primer jugador libre del juego; idempotente por sesión.
    pub fn assign(&self, game_id: &str, session: SessionId) -> Option<u8> {
        let mut games = self
            .assignments
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let players = games.entry(game_id.to_string()).or_default();
        if let Some((_, player)) = players.iter().find(|(owner, _)| *owner == session) {
            return Some(*player);
        }
        let player = (1..=MAX_PLAYERS)
            .find(|candidate| !players.iter().any(|(_, assigned)| assigned == candidate))?;
        players.push((session, player));
        Some(player)
    }

    /// Jugador vigente de la sesión en ese juego, si ya se asignó.
    pub fn player(&self, game_id: &str, session: SessionId) -> Option<u8> {
        let games = self
            .assignments
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        games
            .get(game_id)?
            .iter()
            .find(|(owner, _)| *owner == session)
            .map(|(_, player)| *player)
    }

    /// Libera todos los huecos de la sesión (fin de sesión o cambio de juego).
    pub fn release(&self, session: SessionId) {
        let mut games = self
            .assignments
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for players in games.values_mut() {
            players.retain(|(owner, _)| *owner != session);
        }
        games.retain(|_, players| !players.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(byte: u8) -> SessionId {
        SessionId([byte; 16])
    }

    // TEST-0282 — CR-174: reparto estable, primer hueco y máxima cantidad.
    #[test]
    fn players_are_stable_reuse_gaps_and_stop_at_the_limit() {
        let roster = PlayerRoster::new();
        let first = session(1);
        let second = session(2);
        assert_eq!(roster.assign("cemu", first), Some(1));
        assert_eq!(roster.assign("cemu", first), Some(1));
        assert_eq!(roster.assign("cemu", second), Some(2));
        roster.release(first);
        assert_eq!(roster.assign("cemu", first), Some(1));
        assert_eq!(roster.assign("eden-duo", first), Some(1));
        assert_eq!(roster.player("cemu", first), Some(1));

        for index in 3..=MAX_PLAYERS {
            assert_eq!(roster.assign("cemu", session(index)), Some(index));
        }
        assert_eq!(roster.assign("cemu", session(MAX_PLAYERS + 1)), None);
    }
}
