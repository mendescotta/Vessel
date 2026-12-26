// SPDX-License-Identifier: GPL-3.0-or-later
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Start,
    System,
    Boot,
    Desktop,
    Repositories,
    Packages,
    Review,
    Output,
}

impl Page {
    pub(super) const ALL: [Self; 8] = [
        Self::Start,
        Self::System,
        Self::Boot,
        Self::Desktop,
        Self::Repositories,
        Self::Packages,
        Self::Review,
        Self::Output,
    ];

    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Start => "Start",
            Self::System => "System",
            Self::Boot => "Boot",
            Self::Desktop => "Desktop",
            Self::Repositories => "Repositories",
            Self::Packages => "Packages",
            Self::Review => "Review",
            Self::Output => "Output & build",
        }
    }

    pub(super) fn from_title(title: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|page| page.title() == title)
    }

    pub(super) fn previous(self) -> Option<Self> {
        let index = Self::ALL.iter().position(|page| *page == self)?;
        Self::ALL.get(index.checked_sub(1)?).copied()
    }

    pub(super) fn next(self) -> Option<Self> {
        let index = Self::ALL.iter().position(|page| *page == self)?;
        Self::ALL.get(index + 1).copied()
    }
}
