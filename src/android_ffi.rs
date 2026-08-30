use std::os::fd::RawFd;
use std::sync::Mutex;

use crate::tun::android::AndroidTun;

static ANDROID_TUN: Mutex<Option<AndroidTun>> = Mutex::new(None);

#[no_mangle]
pub extern "C" fn vpns_android_start_tun(fd: RawFd) -> i32 {
    match AndroidTun::from_fd(fd) {
        Ok(tun) => match ANDROID_TUN.lock() {
            Ok(mut slot) => {
                *slot = Some(tun);
                0
            }
            Err(_) => -2,
        },
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn vpns_android_stop_tun() {
    if let Ok(mut slot) = ANDROID_TUN.lock() {
        *slot = None;
    }
}

#[no_mangle]
pub extern "C" fn vpns_android_tun_fd() -> i32 {
    match ANDROID_TUN.lock() {
        Ok(slot) => slot.as_ref().map(|tun| tun.fd()).unwrap_or(-1),
        Err(_) => -2,
    }
}
