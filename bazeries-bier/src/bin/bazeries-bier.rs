use mimalloc::MiMalloc;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

use ::bazeries_bier::init;
use ::bazeries_bier::logger;

///////////// Main

fn main() {
  logger::init();
  init::run();
}
