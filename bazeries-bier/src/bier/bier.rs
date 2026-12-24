
use ellis_std::{
  collections::Config,
  databases::secretsdb::*,
  interfaces::{
    cli::{CLI,CLIConfig},
    CompletionDictionary,
  },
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
    let passphrase: PassphraseSecret = match PassphraseSecret::prompt("Please provide the passphrase to unlock or create the bier:") {
      Ok(passphrase) => passphrase,
      Err(err) => return Err(format!("{}",err)),
    };
    let bier_config: SecretsDBConfig = SecretsDBConfig { path: config.get("path"), hostname: "bazeries.bier".to_string(), passphrase: passphrase };
    match SecretsDB::init(&bier_config,subsystems.add("secrets")) {
      Ok(()) => (),
      Err(err)  => return Err(format!("Failed to initialize vault: {}",err)),
    }
    let cli_config: CLIConfig = CLIConfig { prompt: config.get("prompt"), intro: config.get("intro"), syntax: CompletionDictionary::new(BIER_SYNTAX) };
    CLI::init(&cli_config,&listeners.add("cli"),&subsystems.add("cli"));
    subsystems.finalize();
    Ok(Self {
      config:     config,
      subsystems: subsystems,
      listeners:  listeners,
    })
  }

  pub(crate) fn run(&mut self) {
    loop {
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
