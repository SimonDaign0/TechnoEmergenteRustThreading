use std::{
    io::{Write, stdin, stdout},
    sync::{Arc, Mutex},
    thread::{self, sleep},
    time::Duration,
};

fn main() {
    let counter = Arc::new(Mutex::new(0));

    let counter_cl = Arc::clone(&counter);
    thread::spawn(move || {
        loop {
            sleep(Duration::from_secs(1));
            let mut guard = counter_cl.lock().unwrap();
            *guard += 1;
        }
    });

    let mut input = String::new();
    loop {
        input.clear();

        print!("Tappez un chiffre pour augmenter le compteur: ");
        stdout().flush().unwrap();

        stdin().read_line(&mut input).unwrap();

        let mut guard = counter.lock().unwrap();
        if let Ok(num) = input.trim().parse::<u32>() {
            *guard += num;
        };

        println!("compteur: {}", guard);
    }
}
