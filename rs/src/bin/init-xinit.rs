use rs::{rsbin, spawn};

fn main() {
    spawn!("bspwm", "-c", rsbin!("init-bspwm"));
}
