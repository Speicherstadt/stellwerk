//! Ob gerade ein Selbst-Update läuft oder die neue Version schon an ihrem Platz ist. Das gehört
//! keiner Sitzung: Bricht die Verbindung ab, läuft das Update weiter, und danach muss der Agent
//! enden, auch wenn niemand mehr auf die Antwort wartet. Sonst liefe der alte weiter, und unter
//! Windows scheiterte jedes weitere Update an seiner noch offenen Datei.

use std::sync::Arc;

use tokio::sync::watch;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Idle,
    Running,
    Replaced,
}

#[derive(Debug, Clone)]
pub struct Updates(Arc<watch::Sender<State>>);

impl Default for Updates {
    fn default() -> Self {
        Self(Arc::new(watch::channel(State::Idle).0))
    }
}

/// Das laufende Update; endet es ohne [`Running::replaced`], ist das nächste möglich.
#[derive(Debug)]
pub struct Running(Updates);

impl Updates {
    /// `None`, solange eins läuft und nachdem eins gelang.
    pub fn begin(&self) -> Option<Running> {
        self.change(State::Idle, State::Running)
            .then(|| Running(self.clone()))
    }

    /// Endet, sobald die neue Version an ihrem Platz ist.
    pub async fn replaced(&self) {
        let mut state = self.0.subscribe();
        // Scheitert nur ohne Sender, und den hält `self`.
        let _ = state.wait_for(|state| *state == State::Replaced).await;
    }

    fn change(&self, from: State, to: State) -> bool {
        self.0.send_if_modified(|state| {
            let changes = *state == from;
            if changes {
                *state = to;
            }
            changes
        })
    }
}

impl Running {
    pub fn replaced(self) {
        self.0.change(State::Running, State::Replaced);
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.0.change(State::Running, State::Idle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_update_runs_at_a_time_and_none_after_a_successful_one() {
        let updates = Updates::default();
        let failing = updates.begin().unwrap();
        assert!(updates.begin().is_none());
        drop(failing);
        updates.begin().unwrap().replaced();
        assert!(updates.begin().is_none());
    }
}
