//! This file was heavily inspired and modified from suckless init.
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

use std::env::set_current_dir;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::ptr::null_mut;

use rs::{Sig, SignalSet, WNOHANG, alarm, blocksignals, setsid, sigprocmask, sigwait, waitpid};

const SHUTDOWN: &str = "/del/.dot/otherconfig/shutdown";

fn spawn(set: SignalSet, prog: &str, args: &[&str]) {
    let _ = unsafe {
        Command::new(prog)
            .args(args)
            .pre_exec(move || {
                sigprocmask(Sig::UNBLOCK, &set, null_mut()); // liberate signals for new process
                setsid(); // separate process terminal
                Ok(())
            })
            .spawn()
            .inspect_err(|err| eprintln!("sinit ({prog}) error: {:?}", err))
    };
}

fn main() {
    set_current_dir("/").ok(); // cwd of process blocks umount
    let set = blocksignals();
    let mut sig = 0;
    spawn(set, "/del/.dot/rs/bin/init-setup", &[]);
    loop {
        unsafe {
            alarm(30);
            sigwait(&set, &mut sig);
        }
        match sig {
            Sig::ALRM | Sig::CHLD => unsafe {
                loop {
                    if waitpid(-1, null_mut(), WNOHANG) <= 0 {
                        break;
                    }
                }
            },
            Sig::USR1 => spawn(set, SHUTDOWN, &["poweroff"]),
            Sig::INT => spawn(set, SHUTDOWN, &["reboot"]),
            _ => {}
        }
    }
}
