//! Sidebar navigation items and active selection state for AlurStudio.

/// Top-level workspace destinations listed in the left sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SidebarNavItem {
    #[default]
    Home,
    Templates,
}

impl SidebarNavItem {
    /// Ordered sidebar navigation entries shown under the profile card.
    pub const ALL: [Self; 2] = [Self::Home, Self::Templates];

    /// Display label for the navigation row.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Templates => "Templates",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_sidebar_nav_is_home() {
        assert_eq!(SidebarNavItem::default(), SidebarNavItem::Home);
        assert_eq!(SidebarNavItem::ALL.len(), 2);
        assert_eq!(SidebarNavItem::Home.label(), "Home");
        assert_eq!(SidebarNavItem::Templates.label(), "Templates");
    }
}
