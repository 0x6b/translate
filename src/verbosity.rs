use std::str::FromStr;

use stderrlog::LogLevelNum;

#[derive(Debug, Clone, Copy)]
pub enum Verbosity {
    Error = 0,
    Warn = 1,
    Info = 2,
    Debug = 3,
    Trace = 4,
}

impl FromStr for Verbosity {
    type Err = String;

    fn from_str(v: &str) -> Result<Self, Self::Err> {
        // count number of 'v' in the string
        let chars = v.chars().filter(|&c| c == 'v').count();

        match chars {
            0 => Ok(Verbosity::Error),
            1 => Ok(Verbosity::Warn),
            2 => Ok(Verbosity::Info),
            3 => Ok(Verbosity::Debug),
            4 => Ok(Verbosity::Trace),
            _ => Err(String::from("verbosity should be between 0 and 4")),
        }
    }
}

impl From<Verbosity> for LogLevelNum {
    fn from(v: Verbosity) -> Self {
        match v {
            Verbosity::Error => LogLevelNum::Error,
            Verbosity::Warn => LogLevelNum::Warn,
            Verbosity::Info => LogLevelNum::Info,
            Verbosity::Debug => LogLevelNum::Debug,
            Verbosity::Trace => LogLevelNum::Trace,
        }
    }
}
