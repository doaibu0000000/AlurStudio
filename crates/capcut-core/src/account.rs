//! Account summary and Pro membership card state for the home sidebar.

/// Represents a user profile displayed in the home workspace sidebar card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountSummary {
    pub display_name: String,
    pub user_id: String,
    pub plan_label: String,
    pub status_message: String,
    pub sponsor_label: String,
    pub is_following: bool,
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
            display_name: "Doa Ibu".to_owned(),
            user_id: "7397644818".to_owned(),
            plan_label: "Pro".to_owned(),
            status_message: "Your Pro benefits have expired\nfor 46 day".to_owned(),
            sponsor_label: "Sponsor".to_owned(),
            is_following: false,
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
            sponsor_label: "Sponsor".to_owned(),
            is_following: false,
            is_alternate_account: true,
        }
    }

    /// Returns the active label for the follow action button.
    #[must_use]
    pub fn follow_label(&self) -> &'static str {
        if self.is_following {
            "Following"
        } else {
            "Follow"
        }
    }

    /// Toggles the follow state for the displayed profile.
    pub fn toggle_follow(&mut self) {
        self.is_following = !self.is_following;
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
        assert_eq!(profile.display_name, "Doa Ibu");
        assert_eq!(profile.user_id, "7397644818");
        assert_eq!(profile.plan_label, "Pro");
        assert_eq!(profile.follow_label(), "Follow");
        assert_eq!(profile.sponsor_label, "Sponsor");
        assert!(!profile.is_following);
        assert!(!profile.is_alternate_account);
        assert_eq!(profile.initials(), "D");
    }

    #[test]
    fn toggle_account_and_follow_update_profile_state() {
        let mut profile = AccountSummary::default();
        profile.toggle_follow();
        assert!(profile.is_following);
        assert_eq!(profile.follow_label(), "Following");

        profile.toggle_account();
        assert!(profile.is_alternate_account);
        assert_eq!(profile.display_name, "AlurStudio");

        profile.toggle_account();
        assert!(!profile.is_alternate_account);
        assert_eq!(profile.display_name, "Doa Ibu");
    }
}
