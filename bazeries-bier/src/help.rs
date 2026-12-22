use std::fmt;

use ellis_std::{
  collections::{Fields,HashMap},
  util,
};

use crate::defaults::*;

///////////// Help

#[derive(Debug,Clone)]
pub(crate) struct Help;

impl fmt::Display for Help {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let details: Vec<String> = vec![
      format!(""),
      format!(" Vault Settings"),
      format!(""),
      format!("  --intro <PROMPT>                         Welcome message for CLI (default: {})",DEFAULT_INTRO),
      format!("  <FILE> or --path <FILE>                  Path to bier file (default: {})",DEFAULT_PATH),
      format!("  --prompt <PROMPT>                        Prompt to use for CLI (default: {})",DEFAULT_PROMPT),
      format!("  --cache_dir <DIR>                        Cache directory (default: {})",DEFAULT_CACHE_DIR),
      format!(""),
      format!(" General Application Settings"),
      format!(""),
      format!("  --mode <MODE>                            Mode to run in (default: {}, choices: {})",DEFAULT_MODE,MODE_LIST.join(", ")),
      format!("  --help | -h                              Display this help message"),
      format!("  --version | -V                           Display version"),
    ];
    let fields: Fields = Fields::new(&HashMap::from([
      ("RUNAS",util::bin_name(BUILD_NAME)),
      ("DESCRIPTION",DESCRIPTION.to_string()),
      ("DETAILS",details.join("\n")),
      ("COPYRIGHT",COPYRIGHT.to_string()),
      ("AUTHORS",AUTHORS.to_string()),
    ]));
    let help: String = util::render(&HELP_TEMPLATE.to_string(),&fields);
    write!(f, "{}",help)
  }
}

impl Help {
  pub(crate) fn new() -> Self {
    Self 
  }
}

