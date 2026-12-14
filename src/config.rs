use ellis_std::collections::{Config,ConfigFlag,Configurator,HashMap};

use crate::util;

use crate::defaults::*;

///////////// Config

pub(crate) fn init() -> Config {
  let configurator = Configurator {
    defaults: HashMap::from([
      ("ranas".to_string(),util::bin_name()),
      ("cache_dir".to_string(),DEFAULT_CACHE_DIR.to_string()),
    ]),
    file: Some((DEFAULT_CONFIG_DIR.to_string(),DEFAULT_CONFIG_FILE.to_string())),
    ignore: vec![
      "--help".to_string(),
      "-h".to_string(),
      "--version".to_string(),
      "-V".to_string(),
    ],
    arguments: Vec::new(),
    switches: HashMap::from([
    ]),
    flags: HashMap::new(),
  };
  configurator.to_config()
}
