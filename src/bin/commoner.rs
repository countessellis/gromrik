use mimalloc::MiMalloc;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

use ::gromrik::init;
use ::gromrik::logger;

///////////// Main

fn main() {
  logger::init();
  init::run();
}

