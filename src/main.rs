use std::collections::HashSet;
use std::env;
use std::io;

fn main() {
    let args = env::args().collect::<Vec<_>>();
    if args.len() == 1 {
        let stdin = io::stdin();
        let mut line = String::new();
        while let Ok(n) = stdin.read_line(&mut line)
            && n != 0
        {
            process_line(&line);
            line.clear();
        }
    } else {
        for s in args.iter().skip(1) {
            process_line(s);
        }
    }
}

fn uniql(buf: &str) -> usize {
    buf.chars()
        .filter(|c| c.is_alphanumeric() || c.is_ascii_punctuation())
        .collect::<HashSet<_>>()
        .len()
}

fn process_line(buf: &str) {
    let n = uniql(buf);
    let buf = if buf.ends_with('\n') {
        buf.trim_end_matches('\n')
    } else {
        buf
    };
    println!("\"{buf}\" - {n} ");
}
