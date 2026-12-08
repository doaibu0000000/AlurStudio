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
            user_id: "Software Engineer".to_owned(),
            plan_label: "Pendukung".to_owned(),
            status_message: "Gratis selamanya. Dukunganmu\nmenjaga aplikasi tetap hidup.".to_owned(),
            sponsor_label: "Sponsor".to_owned(),
            is_following: false,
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
        assert_eq!(profile.user_id, "Software Engineer");
        assert_eq!(profile.plan_label, "Pendukung");
        assert_eq!(
            profile.status_message,
            "Gratis selamanya. Dukunganmu\nmenjaga aplikasi tetap hidup."
        );
        assert_eq!(profile.follow_label(), "Follow");
        assert_eq!(profile.sponsor_label, "Sponsor");
        assert!(!profile.is_following);
        assert_eq!(profile.initials(), "D");
    }

    #[test]
    fn toggle_follow_updates_button_label() {
        let mut profile = AccountSummary::default();
        profile.toggle_follow();
        assert!(profile.is_following);
        assert_eq!(profile.follow_label(), "Following");

        profile.toggle_follow();
        assert!(!profile.is_following);
        assert_eq!(profile.follow_label(), "Follow");
    }
}
