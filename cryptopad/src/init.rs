use crate::cryptopad::*;
use crate::help::*;
use crate::mode::*;
use crate::splash::*;
use crate::version::*;

///////////// Run

pub fn run() {
  if let Err(err) = crate::install_signal_handler() { log::error!("Warning: {}", err); }
  log::info!("{}",version());
  let mode: Mode = Mode::mode();
  match mode {
    Mode::Cryptopad=> {
      println!("{}",splash());
      println!("{}",version());
      let mut cryptopad: Cryptopad = match Cryptopad::init() {
        Ok(cryptopad) => cryptopad,
        Err(err) => {
          log::error!("Failed to start cryptopad: {}",err);
          return;
        },
      };
      cryptopad.run();
    },
    Mode::Help => {
      let help: Help = Help::new();
      println!("{}",help);
    },
    Mode::Version => {
      println!("{}",version());
    },
  }
}
