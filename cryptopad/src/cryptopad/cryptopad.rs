
use ellis_std::{
  collections::Config,
  databases::secretsdb::*,
};

use crate::config;

use crate::defaults::*;

///////////// Cryptopad

pub(crate) struct Cryptopad {
  pub(crate) config:     Config,
  pub(crate) subsystems: Subsystems,
}

impl Cryptopad {
  pub(crate) fn init() -> Result<Self,String> {
    log::info!("Initializing {}...",APP_NAME);
    let config: Config = config::init();
    log::debug!("{}",config);
    let mut subsystems: Subsystems = Default::default();
    let passphrase: PassphraseSecret = match PassphraseSecret::prompt("Please provide the passphrase to unlock or create the bier:") {
      Ok(passphrase) => passphrase,
      Err(err) => return Err(format!("{}",err)),
    };
    let bier_config: SecretsDBConfig = SecretsDBConfig { path: config.get("path"), hostname: "cryptopad.bier".to_string(), passphrase: passphrase };
    match SecretsDB::init(&bier_config,subsystems.add("secrets")) {
      Ok(()) => (),
      Err(err)  => return Err(format!("Failed to initialize vault: {}",err)),
    }
    Ok(Self {
      config:     config,
      subsystems: subsystems,
    })
  }

  pub(crate) fn run(&mut self) {
    let command:  String = self.config.get("command");
    let filename: String = self.config.get("filename");
    if command.is_empty() {
      eprintln!("Error: Command required!");
    } else {
      match command.as_str() {
        "new"                 => self.new(&filename),
        "edit"                => self.edit(&filename),
        "delete"|"remove"     => self.delete(&filename),
        "import"|"add"|"load" => self.import(&filename),
        "export"              => self.export(&filename),
        "list"                => self.list(),
        _ => eprintln!("ERROR: Unsupported command: {}",command),
      }
    }
    match SecretsDBClient::exit(&self.subsystems.channel("secrets")) {
      Ok(()) => {},
      Err(err) => eprintln!("ERROR: Exit command to bier failed, changes might not have been saved: {}",err),
    }
  }
}
