use mimalloc::MiMalloc;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

use ::cryptopad::init;
use ::cryptopad::logger;

///////////// Main

fn main() {
  logger::init();
  init::run();
}
