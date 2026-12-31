use crossterm::{
    event::{self, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw,mode},
};
use std::io::{self, Write};
use std::time::Instant;

fn intro() {
    println!("Hello, world!");
}

fn vission() -> io::Result<()> {
    
}












fn main() {
    let name = "Femi";
    let age = 20;
    let mut score = 0;

    score += 5;

    println!("Name:{}", name);
    println!("Score:{}", score);
    println!("Age: {}", age);
}