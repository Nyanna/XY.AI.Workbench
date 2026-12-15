use rustir::run;
use std::env::args;
use std::io::{stderr, stdout};
use std::process::exit;
fn main() {
    let code = run(
        args().skip(1),
        &mut stdout(),
        &mut stderr(),
    );
    exit(code);
}
