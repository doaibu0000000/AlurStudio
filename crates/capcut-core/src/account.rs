//! Account summary and Pro membership card state for the home sidebar.

/// Represents a user profile displayed in the home workspace sidebar card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountSummary {
    pub display_name: String,
    pub user_id: String,
    pub plan_label: String,
    pub status_message: String,
    pub action_label: String,
    pub is_alternate_account: bool,
}

impl Default for AccountSummary {
    fn default() -> Self {
        Self::primary()
    }
}

impl AccountSummary {
    /// Default creator profile shown on launch.
    #[must_use]
    pub fn primary() -> Self {
        Self {
            display_name: "Doa Ibu675".to_owned(),
            user_id: "7397644818".to_owned(),
            plan_label: "Pro".to_owned(),
            status_message: "Your Pro benefits have expired\nfor 46 day".to_owned(),
            action_label: "Join Pro".to_owned(),
            is_alternate_account: false,
        }
    }

    /// Secondary workspace profile used when switching accounts from the card.
    #[must_use]
    pub fn secondary() -> Self {
        Self {
            display_name: "AlurStudio".to_owned(),
            user_id: "1048295310".to_owned(),
            plan_label: "Pro".to_owned(),
            status_message: "Your Pro benefits have expired\nfor 46 day".to_owned(),
            action_label: "Join Pro".to_owned(),
            is_alternate_account: true,
        }
    }

    /// Toggles between the primary and secondary workspace profiles.
    pub fn toggle_account(&mut self) {
        *self = if self.is_alternate_account {
            Self::primary()
        } else {
            Self::secondary()
        };
    }

    /// Returns the short single-letter fallback/monogram if no portrait photo is bound.
    #[must_use]
    pub fn initials(&self) -> String {
        self.display_name
            .chars()
            .find(|ch| ch.is_alphanumeric())
            .map(|ch| ch.to_ascii_uppercase().to_string())
            .unwrap_or_else(|| "A".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_account_matches_sidebar_profile_defaults() {
        let profile = AccountSummary::default();
        assert_eq!(profile.display_name, "Doa Ibu675");
        assert_eq!(profile.user_id, "7397644818");
        assert_eq!(profile.plan_label, "Pro");
        assert_eq!(profile.action_label, "Join Pro");
        assert!(!profile.is_alternate_account);
        assert_eq!(profile.initials(), "D");
    }

    #[test]
    fn toggle_account_switches_profiles_round_trip() {
        let mut profile = AccountSummary::default();
        profile.toggle_account();
        assert!(profile.is_alternate_account);
        assert_eq!(profile.display_name, "AlurStudio");

        profile.toggle_account();
        assert!(!profile.is_alternate_account);
        assert_eq!(profile.display_name, "Doa Ibu675");
    }
}
