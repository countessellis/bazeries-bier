use crate::bier::*;
use crate::help::*;
use crate::mode::*;
use crate::splash::*;
use crate::version::*;

///////////// Run

pub fn run() {
  log::info!("{}",version());
  let mode: Mode = Mode::mode();
  match mode {
    Mode::Bier=> {
      println!("{}",splash());
      println!("{}",version());
      let mut bier: Bier = match Bier::new() {
        Ok(bier) => bier,
        Err(err) => {
          log::error!("Failed to start bier: {}",err);
          return;
        },
      };
      bier.test();
      loop {}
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
