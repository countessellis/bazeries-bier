
use ellis_std::{
  collections::Config,
  databases::secretsdb::*,
  interfaces::cli::CLI,
  protocol::*,
};

use crate::config;

use crate::defaults::*;

///////////// Bier

pub(crate) struct Bier {
  pub(crate) config:     Config,
  pub(crate) subsystems: Subsystems,
  pub(crate) listeners:  SubsystemListeners,
}

impl Bier {
  pub(crate) fn new() -> Result<Self,String> {
    log::info!("Initializing {}...",APP_NAME);
    let config: Config = config::init();
    log::debug!("{}",config);
    let mut subsystems: Subsystems = Default::default();
    let mut listeners: SubsystemListeners = Default::default();
    match SecretsDB::init(&config.get("path"),&"test".to_string(),subsystems.add("secrets")) {
      Ok(()) => (),
      Err(err)  => return Err(format!("Failed to initialize vault: {}",err)),
    }
    CLI::init(&config,&listeners.add("cli"));
    Ok(Self {
      config:     config,
      subsystems: subsystems,
      listeners:  listeners,
    })
  }

  pub(crate) fn run(&mut self) {
    loop {
      let mut exit: bool = false;
      for request in self.listeners.channel("cli").try_iter() {
        match request.operation.downcast::<String>() {
          Ok(command) => {
            let response: SubsystemResponse = self.process(&command);
            if request.response.send(Box::new(response.clone())).is_err() {
              log::error!("Failed to send response to CLI.");
            }
            match response {
              SubsystemResponse::Exit => return,
              _ => {},
            }
          },
          Err(_) => log::error!("Failed to decode command."),
        }
      }
    }
  }
}
