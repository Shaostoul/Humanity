//! Can the released game come in here? (2027-01-01) A game joins the shared world only when its ship is this server's
//! (handlers/game_state.rs `join_refusal`), and a server that follows main has a changed ship before the next release does: in
//! between, nobody who downloads the game can come in. Server Settings > Waiting line says so to the owner (admin/world_line.rs);
//! `just servers` and the deploy say the same (scripts/released-ship.js, which writes the file this reads after each release).

use serde::Deserialize;

/// data/server/released_ship.json: the newest release and its ship.
#[derive(Deserialize)]
pub struct Released {
    pub version: String,
    pub ship: String,
}

impl Released {
    /// The file in `data`; None when it is not there or cannot be read.
    pub fn load(data: &std::path::Path) -> Option<Released> {
        serde_json::from_str(&std::fs::read_to_string(data.join("server").join("released_ship.json")).ok()?).ok()
    }

    /// The release whose game has another ship than `ours`. None when it is the same; on a server without a ship; and on one newer than
    /// the file, which is that newer release itself: its own ship is written down only after it is out.
    pub fn shut_out(self, ours: &str, our_version: &str) -> Option<String> {
        (!ours.is_empty() && self.version == our_version && self.ship != ours).then_some(self.version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn released() -> Released {
        Released { version: "0.9.0".into(), ship: "aa".into() }
    }

    #[test]
    fn the_owner_hears_it_only_when_the_released_game_has_another_ship() {
        assert_eq!(released().shut_out("bb", "0.9.0").as_deref(), Some("0.9.0"));
        assert_eq!(released().shut_out("aa", "0.9.0"), None, "the same ship");
        assert_eq!(released().shut_out("", "0.9.0"), None, "no ship here");
        assert_eq!(released().shut_out("bb", "0.10.0"), None, "a newer release's own server");
    }

    #[test]
    fn the_file_that_ships_is_read() {
        let it = Released::load(std::path::Path::new("data")).expect("data/server/released_ship.json");
        assert_eq!(it.ship.len(), 16, "a ship's fingerprint");
    }
}
