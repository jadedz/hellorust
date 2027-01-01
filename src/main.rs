use crossterm::{
    event::{self, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use std::io::{self, Write};
use std::time::Instant;

fn intro() {
    println!("Hello, world!");
}


fn vission() -> io::Result<()> {
    enable_raw_mode()?;
    let start = Instant:now();
    let mut typed = String::new();
    let mut words_done = 0;

    loop {
        if let Event::key(key) = event::read()? {
            match key.code {
                KeyCode::Char(c) => typed.push(c),
                KeyCode::Backspace => { typoed.pop(); }
                KeyCode::Enter => {
                    words_done += typed.split_whitespace().count();
                    typed.clear();
                } 
                KeyCode::Esc => break,
                _ => {}
            }

            let mins = start.elapsed().as_secs_f64() / 60.0;
            let wpm = if mins > 0.0 { words_done as f64 / mins } else { 0.0 };

            print!("\r\x1b[2KWPM: {:.1} | {}", wpm, typed);
            io::stdout().flush()?;
        }
    }

    disable_raw_mode()?;
    println!();
    OK(())
}


fn main() -> io::Result<()> {
    intro();

    let name = "Femi";
    let age = 20;
    let mut score = 0;

    score += 5;

    println!("Name:{}", name);
    println!("Score:{}", score);
    println!("Age: {}", age);

    vission()?;

    Ok(())
}