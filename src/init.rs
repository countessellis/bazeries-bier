use crate::help::*;
use crate::mode::*;
use crate::splash::*;
use crate::version::*;

///////////// Run

pub fn run() {
  log::info!("{}",version());
  let mode: Mode = Mode::mode();
  match mode {
    Mode::Vault => {
      println!("{}",splash());
      println!("{}",version());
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
