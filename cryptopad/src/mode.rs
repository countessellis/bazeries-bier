use std::{env::{args,Args},fmt,str::FromStr};

///////////// Mode

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Mode {
  Cryptopad,
  Help,
  Version,
}

impl Default for Mode {
  fn default() -> Self {
    Mode::Cryptopad
  }
}

impl FromStr for Mode {
  type Err = &'static str;
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s.to_lowercase().as_str() {
      "cryptopad"   => Ok(Mode::Cryptopad),
      "help"    => Ok(Mode::Help),
      "version" => Ok(Mode::Version),
      _         => Ok(Default::default()),
    }
  }
}

impl fmt::Display for Mode {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let mode: &str = match self {
      Mode::Cryptopad => "cryptopad",
      Mode::Help      => "help",
      Mode::Version   => "version",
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
          None => {},
        },
        "--help"|"-h"    => return Mode::Help,
        "--version"|"-V" => return Mode::Version,
        _ => {},
      }
    }
    Default::default()
  }
}

