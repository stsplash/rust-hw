use std::io::{self, Read};

fn main() {
    let mut buffer: Vec<u8> = Vec::new();
    io::stdin().read_to_end(&mut buffer).unwrap();

    let mut word_count: i32 = 0;
    let mut in_word: bool = false;
    let mut line_count: i32 = 0;

    for byte in &buffer {
        if byte.is_ascii_whitespace() {
            if in_word {
                word_count += 1;
                in_word = false;
            }
        } else { in_word = true; }

        if byte == &b'\n' { line_count += 1; }
    }

    if in_word {
        word_count += 1;
    }

    println!("{} {} {}", line_count, word_count, buffer.len());
}
