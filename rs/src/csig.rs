use core::ffi::c_int;
use core::ptr::null_mut;

pub type SignalSet = [u64; 16];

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

unsafe extern "C" {
    pub fn sigfillset(s: *mut SignalSet) -> i32;
    pub fn sigprocmask(how: i32, s: *const SignalSet, old: *mut SignalSet) -> i32;
    pub fn sigwait(s: *const SignalSet, sig: *mut i32) -> i32;
    pub fn alarm(n: u32) -> u32;
    pub fn waitpid(pid: i32, st: *mut i32, opt: i32) -> i32;
    pub fn setsid() -> i32;
}

pub fn blocksignals() -> SignalSet {
    let mut set = [0; 16];
    unsafe {
        // select all signals
        sigfillset(&mut set);
        //  block them all (needed for sigwait)
        sigprocmask(Sig::BLOCK, &set, null_mut());
    }
    set
}
