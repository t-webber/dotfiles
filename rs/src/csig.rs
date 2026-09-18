use core::ffi::c_int;
use core::ptr::null_mut;
use std::os::unix::process::CommandExt as _;
use std::process::Command;

unsafe extern "C" {
    pub fn sigfillset(s: *mut SignalSet) -> i32;
    pub fn sigprocmask(how: i32, s: *const SignalSet, old: *mut SignalSet) -> i32;
    pub fn sigwait(s: *const SignalSet, sig: *mut i32) -> i32;
    pub fn alarm(n: u32) -> u32;
    pub fn waitpid(pid: i32, st: *mut i32, opt: i32) -> i32;
    pub fn setsid() -> i32;
}

pub const WNOHANG: c_int = 1;

pub struct Sig;
impl Sig {
    pub const ALRM: c_int = 14;
    pub const CHLD: c_int = 17;
    pub const INT: c_int = 2;
    pub const USR1: c_int = 10;
}
impl Sig {
    pub const BLOCK: c_int = 0;
    pub const UNBLOCK: c_int = 1;
}
impl Sig {
    pub fn alarm(seconds: u32) {
        unsafe { alarm(seconds) };
    }
}

#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct SignalSet([u64; 16]);

impl SignalSet {
    pub fn blockall() -> Self {
        let mut this = Self([0; 16]);
        unsafe {
            // select all signals
            sigfillset(&mut this);
            //  block them all (needed for sigwait)
            sigprocmask(Sig::BLOCK, &this, null_mut());
        }
        this
    }

    pub fn wait_next(&self) -> i32 {
        let mut sig = 0;
        unsafe {
            sigwait(self, &mut sig);
        }
        sig
    }

    pub fn spawn_release(self, prog: &str, args: &[&str]) {
        let _ = unsafe {
            Command::new(prog)
                .args(args)
                .pre_exec(move || {
                    // liberate signals for new process
                    sigprocmask(Sig::UNBLOCK, &self, null_mut());
                    setsid(); // separate process terminal
                    Ok(())
                })
                .spawn()
                .inspect_err(|err| eprintln!("sinit ({prog}) error: {:?}", err))
        };
    }
}
