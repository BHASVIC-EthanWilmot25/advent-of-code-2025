use std::io::prelude::*;
use std::fs::File;
use std::fs::read_to_string;
use std::io;

fn main() {  
    let mut lines = read_lines("i01.txt");
    let mut temp = String::new();
    let mut dial: i32 = 50;
    let mut zeroes: i32 = 0;

    for mut item in lines {
        temp = item.clone(); 

        if temp.chars().nth(0) == Some('L') {
           temp.remove(0);
           dial = dec(dial,(temp.parse::<i32>().expect("didn't work"))); 
           println!("Subtracting {:?}", temp.parse::<i32>().expect("didn't work"));
        }
        else if temp.chars().nth(0) == Some('R') {
            temp.remove(0);
            dial = inc(dial,temp.parse::<i32>().expect("didnt work"));
            println!("Adding {:?}", temp.parse::<i32>().expect("didnt work"));
        }
        println!("value of dial is {}", dial);
        if dial == 0 {
            zeroes = zeroes + 1;
            println!("Found a zero, number {}",zeroes);
        }
    }
    println!("Found {} zeroes" ,zeroes);
}

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn inc(mut ptr: i32, increment: i32) -> i32 {
    for i in 0..increment {
        ptr = ptr + 1;
        if ptr > 99 {ptr = 0};
    }
    return ptr;
}
// 203.163.

fn dec(mut ptr: i32, decrement: i32) -> i32 {
    for i in 0..decrement {
        ptr = ptr - 1;
        if ptr < 0 {ptr = 99};
    }
    return ptr;
}
