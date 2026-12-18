use crossbeam_channel::{unbounded,Sender};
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
  pub(crate) vault:  Sender<SubsystemRequest>,
}

impl Bier {
  pub(crate) fn new() -> Result<Bier,String> {
    log::info!("Initializing {}...",APP_NAME);
    let config: Config = config::init();
    log::debug!("{}",config);
    let (tx,rx) = unbounded::<SubsystemRequest>();
    match SecretsDB::new(&config.get("vault_path"),&"test".to_string(),rx) {
      Ok(vault) => (),
      Err(err)  => return Err(format!("Failed to initialize vault: {}",err)),
    }
    Ok(Self {
      config: config.clone(),
      vault:  tx,
    })
  }
}
