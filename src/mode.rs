use std::{env::{args,Args},fmt,str::FromStr};

use crate::defaults::*;

use crate::util;

///////////// Mode

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Mode {
  Bier,
  Help,
  Version,
}

impl Default for Mode {
  fn default() -> Self {
    Mode::Bier
  }
}

impl FromStr for Mode {
  type Err = &'static str;
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s.to_lowercase().as_str() {
      "bier"   => Ok(Mode::Bier),
      "help"    => Ok(Mode::Help),
      "version" => Ok(Mode::Version),
      _         => Ok(Default::default()),
    }
  }
}

impl fmt::Display for Mode {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let mode: &str = match self {
      Mode::Bier    => "bier",
      Mode::Help    => "help",
      Mode::Version => "version",
    };
    write!(f, "{}",mode)
  }
}

impl Mode {
  pub(crate) fn mode() -> Mode {
    log::info!("Getting mode from arguments.");
    let mut args: Args = args();
    while let Some(arg) = args.next() {
      match arg.as_str() {
        "--mode" => match args.next() {
          Some(mode) => match Mode::from_str(mode.as_str()) {
            Ok(mode) => return mode,
            Err(_)   => return Default::default(),
          },
          None        => {},
        },
        "--help"|"-h"    => return Mode::Help,
        "--version"|"-V" => return Mode::Version,
        _ => {},
      }
    }
    Default::default()
  }
}

