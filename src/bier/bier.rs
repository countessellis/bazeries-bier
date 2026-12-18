use crossbeam_channel::{bounded,unbounded};
use std::{
  thread,
  time::Duration,
};

use ellis_std::{
  collections::Config,
  databases::SecretsDB,
  protocol::*,
};

use crate::config;

use super::*;

use crate::bier::*;
use crate::defaults::*;

///////////// Bier

pub(crate) struct Bier {
  pub(crate) config: Config,
  pub(crate) vault:  SecretsDB,
}

impl Bier {
  pub(crate) fn new() -> Result<Bier,String> {
    log::info!("Initializing {}...",APP_NAME);
    let config: Config = config::init();
    log::debug!("{}",config);
    let vault: SecretsDB = match SecretsDB::new(&config.get("vault_path"),&"test".to_string()) {
      Ok(vault) => vault,
      Err(err)  => return Err(format!("Failed to initialize vault: {}",err)),
    };
    Ok(Self {
      config: config.clone(),
      vault:  vault,
    })
  }
}
