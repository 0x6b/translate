use std::{
    fmt,
    fmt::{Display, Formatter},
    ops::Deref,
    str::FromStr,
    time::Duration,
};

#[derive(Debug, Clone, Copy)]
pub enum Theme {
    Dark([&'static str; 2]),
    Light([&'static str; 2]),
}

impl Theme {
    fn dark() -> Self {
        Self::Dark(["bright black", "bright white"])
    }

    fn light() -> Self {
        Self::Light(["bright black", "black"])
    }
}

impl Display for Theme {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Dark(_) => write!(f, "dark"),
            Self::Light(_) => write!(f, "light"),
        }
    }
}

impl Deref for Theme {
    type Target = [&'static str; 2];

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Dark(palette) | Self::Light(palette) => palette,
        }
    }
}

impl From<termbg::Theme> for Theme {
    fn from(theme: termbg::Theme) -> Self {
        match theme {
            termbg::Theme::Dark => Self::dark(),
            termbg::Theme::Light => Self::light(),
        }
    }
}

impl FromStr for Theme {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str().chars().next().unwrap_or_default() {
            'd' => Ok(Self::dark()),
            'l' => Ok(Self::light()),
            'a' => Ok(termbg::theme(Duration::from_millis(10))
                .unwrap_or(termbg::Theme::Dark)
                .into()),
            _ => Err("Invalid theme".to_string()),
        }
    }
}
