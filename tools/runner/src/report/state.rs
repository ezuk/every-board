//! What is known about one game in one respect.

/// The words of the plan for how a check ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum State {
    /// The check passed. Says how much it covered.
    Yes(String),
    /// The check found this.
    No(String),
    /// The engine does not offer this for the game, for this reason.
    Unsupported(String),
    /// The check was stopped because it took too long.
    Timeout,
    /// The check leaves the game out, for this reason.
    Skipped(String),
    /// Java itself could not do it, for this reason.
    Upstream(String),
    /// Nothing has been run, or not everything that is needed.
    #[default]
    Unknown,
}

impl State {
    /// All the words, in the order of the summary.
    pub(super) const WORDS: [&str; 7] =
        ["yes", "no", "unsupported", "timeout", "skipped", "upstream failure", "unknown"];

    pub(super) fn yes() -> Self {
        Self::Yes(String::new())
    }

    pub(super) fn word(&self) -> &'static str {
        Self::WORDS[match self {
            Self::Yes(_) => 0,
            Self::No(_) => 1,
            Self::Unsupported(_) => 2,
            Self::Timeout => 3,
            Self::Skipped(_) => 4,
            Self::Upstream(_) => 5,
            Self::Unknown => 6,
        }]
    }

    fn detail(&self) -> &str {
        match self {
            Self::Yes(text)
            | Self::No(text)
            | Self::Unsupported(text)
            | Self::Skipped(text)
            | Self::Upstream(text) => text,
            Self::Timeout | Self::Unknown => "",
        }
    }

    /// The word, and what there is to say about it.
    pub(super) fn text(&self) -> String {
        match self.detail() {
            "" => self.word().to_owned(),
            detail => format!("{}: {}", self.word(), detail.replace(['\n', '\t'], " ")),
        }
    }

    pub(super) fn is_yes(&self) -> bool {
        matches!(self, Self::Yes(_))
    }

    /// This, unless it passed. Then what comes next decides.
    pub(super) fn and(self, next: impl FnOnce() -> Self) -> Self {
        if self.is_yes() { next() } else { self }
    }
}
