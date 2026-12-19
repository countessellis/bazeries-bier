
use ellis_std::{
  collections::Config,
  databases::secretsdb::*,
  protocol::*,
};

use crate::config;

use crate::defaults::*;

///////////// Bier

pub(crate) struct Bier {
  pub(crate) config:     Config,
  pub(crate) subsystems: Subsystems,
}

impl Bier {
  pub(crate) fn new() -> Result<Bier,String> {
    log::info!("Initializing {}...",APP_NAME);
    let config: Config = config::init();
    log::debug!("{}",config);
    let mut subsystems: Subsystems = Default::default();
    match SecretsDB::init(&config.get("path"),&"test".to_string(),subsystems.add("secrets")) {
      Ok(()) => (),
      Err(err)  => return Err(format!("Failed to initialize vault: {}",err)),
    }
    Ok(Self {
      config:     config,
      subsystems: subsystems,
    })
  }

  pub(crate) fn test(&mut self) {
    let _ = SecretsDBClient::insert_secret(&self.subsystems.channel("secrets"),&"test".to_string(),&Secret::new(&"test_key".to_string(),&"test_value".to_string()));
  }
}
