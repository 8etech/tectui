// SPDX-License-Identifier: MPL-2.0

mod canvas;
mod form;
mod native;
mod shell;
#[cfg(test)]
mod tests;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let hosted = match args.as_slice() {
        [option, mode] if option == "--mode" && mode == "hosted" => true,
        [option, mode] if option == "--mode" && mode == "standalone" => false,
        _ => return Err("usage: tectui-runtime-m0 --mode standalone|hosted".into()),
    };
    native::run(hosted)
}
