//! This file was inspired and heavily modified from suckless init.
//! [Original source](https://git.suckless.org/sinit/file/sinit.c.html)
//!
//! Original licence:
//!
//! MIT/X Consortium License
//!
//! © 2014-2015 Dimitris Papastamos <sin@2f30.org>
//!
//! Permission is hereby granted, free of charge, to any person obtaining a
//! copy of this software and associated documentation files (the "Software"),
//! to deal in the Software without restriction, including without limitation
//! the rights to use, copy, modify, merge, publish, distribute, sublicense,
//! and/or sell copies of the Software, and to permit persons to whom the
//! Software is furnished to do so, subject to the following conditions:
//!
//! The above copyright notice and this permission notice shall be included in
//! all copies or substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//! IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//! FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
//! THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//! LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
//! FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
//! DEALINGS IN THE SOFTWARE.

use std::panic;
use std::ptr::null_mut;

use rs::{Sig, SignalSet, WNOHANG, rsbin, spawn, waitpid};

#[used]
static VERSION: &str = "\nversion:rs-5\n";

const SHUTDOWN: &str = "/del/.dot/otherconfig/shutdown";

fn reap() {
    unsafe { while waitpid(-1, null_mut(), WNOHANG) > 0 {} }
}

fn main() {
    let set = SignalSet::blockall();
    set.spawn_release("/del/.dot/rs/bin/init-setup", &[]);
    Sig::alarm(200);
    loop {
        match set.wait_next() {
            Sig::ALRM => {
                Sig::alarm(200);
                if !dbg!(spawn!("ps", "-ax"; output: 1).lines().any(|x| x.contains("nt log"))) {
                    set.spawn_release(&rsbin!("nt"), &["log"])
                }
                reap()
            }
            Sig::CHLD => reap(),
            Sig::USR1 => set.spawn_release(SHUTDOWN, &["poweroff"]),
            Sig::INT => set.spawn_release(SHUTDOWN, &["reboot"]),
            _ => {}
        };
    }
}
