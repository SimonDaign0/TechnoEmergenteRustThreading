#[cfg(not(target_os = "linux"))]
compile_error!("Plateforme linux supporte seulement!");

use std::io::stdin;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering::{Acquire, Release};
use std::thread;
use std::time::Duration;

fn main() {
    let a = Arc::new(AtomicU32::new(0));
    let threads_awake = Arc::new(AtomicU32::new(0));

    for n in 1..=2 {
        let a = Arc::clone(&a);
        let awake_threads = Arc::clone(&threads_awake);

        thread::spawn(move || {
            while a.load(Acquire) == 0 {
                wait_bitset(&a, 0, n); //0b00000001 et 0b00000010
            }
            println!("Thread {} réveillé", n);
            awake_threads.fetch_add(1, Release);
        });
    }

    let mut input = String::new();
    while threads_awake.load(Acquire) < 2 {
        input.clear();
        println!("Numero du thread a réveiller: ");
        stdin().read_line(&mut input).unwrap();

        if let Ok(num) = input.trim().parse::<u32>() {
            a.store(1, Release);
            wake_bitset(&a, 2, num);
            sleep(Duration::from_millis(10)); // laisser le temps au fetch_add d'arriver
        }
    }

    println!("tout les threads sont éveilée");
}

pub fn sleep(dur: Duration) {
    let ts = libc::timespec {
        tv_sec: dur.as_secs() as libc::time_t,
        tv_nsec: dur.subsec_nanos() as libc::c_long,
    };

    unsafe {
        libc::syscall(
            libc::SYS_futex,
            &0u32 as *const u32,
            libc::FUTEX_WAIT,
            0,
            &ts as *const libc::timespec,
        );
    }
}

pub fn wait(a: &AtomicU32, expected: u32) {
    unsafe {
        libc::syscall(
            libc::SYS_futex,
            a as *const AtomicU32,
            libc::FUTEX_WAIT,
            expected,
            std::ptr::null::<libc::timespec>(),
        );
    }
}

pub fn wake(a: &AtomicU32, th_count: u32) {
    unsafe {
        libc::syscall(
            libc::SYS_futex,
            a as *const AtomicU32,
            libc::FUTEX_WAKE,
            th_count, // Le nombre de thread a réveiller
        );
    }
}

pub fn wait_bitset(a: &AtomicU32, expected: u32, mask: u32) {
    unsafe {
        libc::syscall(
            libc::SYS_futex,
            a as *const AtomicU32,
            libc::FUTEX_WAIT_BITSET,
            expected,
            std::ptr::null::<libc::timespec>(), //timeout
            std::ptr::null::<libc::timespec>(), //ignoree
            mask, //le mask de bits utiliser pour reveiller etre reveillee
        );
    }
}

pub fn wake_bitset(a: &AtomicU32, th_count: u32, mask: u32) {
    unsafe {
        libc::syscall(
            libc::SYS_futex,
            a as *const AtomicU32,
            libc::FUTEX_WAKE_BITSET,
            th_count,                           // Le nombre de thread a réveiller
            std::ptr::null::<libc::timespec>(), //ignoree
            std::ptr::null::<libc::timespec>(), //ignoree
            mask, //le mask de bits utiliser pour reveiller le wait_bitset
        );
    }
}
