use rc4_core::session::SessionDeps;
use rc4_proto::{Language, StatePush, Theme};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::{broadcast, watch};

/// Everything a connected phone hears without asking: the computer's state, the language
/// and the theme.
pub(crate) struct Pushes {
    states: Option<broadcast::Receiver<StatePush>>,
    language: Option<watch::Receiver<Language>>,
    theme: Option<watch::Receiver<Theme>>,
}

impl Pushes {
    pub fn new(deps: &SessionDeps) -> Self {
        Self {
            states: Some(deps.platform.subscribe()),
            language: Some(deps.language.clone()),
            theme: Some(deps.theme.clone()),
        }
    }

    /// Safe to drop while waiting: nothing is lost. A source that has ended is not asked again.
    pub async fn next(&mut self) -> StatePush {
        loop {
            tokio::select! {
                state = next_state(&mut self.states) => match state {
                    Ok(state) => return state,
                    Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => self.states = None,
                },
                language = next_choice(&mut self.language) => match language {
                    Some(language) => return StatePush::Language(language),
                    None => self.language = None,
                },
                theme = next_choice(&mut self.theme) => match theme {
                    Some(theme) => return StatePush::Theme(theme),
                    None => self.theme = None,
                },
            }
        }
    }
}

async fn next_state(
    states: &mut Option<broadcast::Receiver<StatePush>>,
) -> Result<StatePush, RecvError> {
    match states {
        Some(rx) => rx.recv().await,
        None => std::future::pending().await,
    }
}

async fn next_choice<T: Copy>(choice: &mut Option<watch::Receiver<T>>) -> Option<T> {
    match choice {
        Some(rx) => {
            rx.changed().await.ok()?;
            Some(*rx.borrow_and_update())
        }
        None => std::future::pending().await,
    }
}
