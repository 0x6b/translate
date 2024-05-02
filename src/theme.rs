use std::{
    fmt,
    fmt::{Display, Formatter},
};

use strum::EnumProperty;
use strum_macros::{EnumIter, EnumProperty, EnumString};

#[derive(Default, Debug, Clone, Copy, EnumIter, EnumString, EnumProperty)]
pub enum Theme {
    #[strum(serialize = "dark", props(highlight = "bright white", default = "bright black"))]
    #[default]
    Dark,
    #[strum(serialize = "light", props(highlight = "black", default = "bright black"))]
    Light,
}

impl Display for Theme {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}", self.get_str("serialize").unwrap_or_default())
    }
}
