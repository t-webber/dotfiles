use std::env;

use rs::{FileKind, expand, upanic};

// rsdir to something in ./*/
// rsdir to bin
// rsidr to d gives the same path lots of times
// should use fd -level 3 and then grep what it needs in it, concurrenty from
// env, and then you resolv where to go based on grep /yvl then grep /y

fn main() {
    if env::args().count() != 2 {
        upanic!("Usage: {} <path>", env::args().next().unwrap())
    }
    println!("{}", expand(env::args().nth(1).unwrap(), FileKind::Folder).join("\n"))
}
