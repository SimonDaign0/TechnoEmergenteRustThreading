use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering::Relaxed;
use std::thread;
use std::time::Duration;

fn main() {
    let winner = Arc::new(AtomicU32::new(0));

    for id in 1..=3 {
        let winner = Arc::clone(&winner);
        thread::spawn(move || some_work(id, winner, Duration::from_secs(id as u64)));
    }

    while winner.load(Relaxed) == 0 {
        thread::sleep(Duration::from_secs(4));
    }

    println!("Tache gagnante: {}", winner.load(Relaxed));
}

fn some_work(task_id: u32, report_win: Arc<AtomicU32>, duration: Duration) {
    thread::sleep(duration);
    let _ = report_win.compare_exchange(0, task_id, Relaxed, Relaxed);
}
