//! Settings tabs and the reset-confirmation state machine.

use tessera::i18n::Lang;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SettingsTab {
    General,
    Scan,
    Interface,
    About,
}

/// Two-step confirmation state for the destructive "reset defaults" action.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ResetConfirmation {
    #[default]
    Idle,
    Pending,
}

/// Pure state machine for the reset button: first click arms, second click
/// commits, cancel (or leaving the About tab) disarms. Kept free of egui so the
/// interaction can be unit-tested.
pub(super) fn next_reset_confirmation(
    current: ResetConfirmation,
    primary_clicked: bool,
    cancel_clicked: bool,
) -> (ResetConfirmation, bool) {
    if cancel_clicked {
        return (ResetConfirmation::Idle, false);
    }
    match (current, primary_clicked) {
        (ResetConfirmation::Idle, true) => (ResetConfirmation::Pending, false),
        (ResetConfirmation::Pending, true) => (ResetConfirmation::Idle, true),
        _ => (current, false),
    }
}

impl SettingsTab {
    pub(super) const ALL: [Self; 4] = [Self::General, Self::Scan, Self::Interface, Self::About];

    pub(super) fn from_index(index: u8) -> Self {
        Self::ALL
            .get(index as usize)
            .copied()
            .unwrap_or(Self::General)
    }

    pub(super) fn index(self) -> u8 {
        match self {
            Self::General => 0,
            Self::Scan => 1,
            Self::Interface => 2,
            Self::About => 3,
        }
    }

    /// Stable, language-independent salt for the tab button's egui Id.
    pub(super) fn code(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Scan => "scan",
            Self::Interface => "interface",
            Self::About => "about",
        }
    }

    pub(super) fn label(self, lang: Lang) -> &'static str {
        match self {
            Self::General => lang.t("General", "通用"),
            Self::Scan => lang.t("Scanning", "扫描"),
            Self::Interface => lang.t("Interface", "界面"),
            Self::About => lang.t("About", "关于"),
        }
    }
}
