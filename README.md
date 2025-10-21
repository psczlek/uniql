# uniql

`uniql` displays the number of **unique** characters in input strings:

```
$ uniql 'worm' 'default' 'dividend' 'century'
"worm" - 4
"default" - 7
"dividend" - 5
"century" - 7

$ openssl rand -hex 128 | uniql
"ee5902a3cc242a7a4b69f2cd7391a3fa108a8988cddd8d697e4e4d11bd2cba23a8f7455e941205a738e5db1a53cd46b6173b9ead0887c283e33b5c82b1580d3466fe8e0e0fc399a1d707cd60af246111ecf6bb846e9ce59073dfee55031d7a5b779e7253863d55c7c79b9dbbac1ee024dbbd95b12a6a302d51babc1182f9cb8b" - 16

$ cat src/main.rs | uniql
"use std::collections::HashSet;" - 16
"use std::env;" - 9
"use std::io;" - 9
"" - 0
"fn main() {" - 8
"    let args = env::args().collect::<Vec<_>>();" - 21
"    if args.len() == 1 {" - 15
"        let stdin = io::stdin();" - 13
"        let mut line = String::new();" - 16
"        while let Ok(n) = stdin.read_line(&mut line)" - 21
"            && n != 0" - 5
"        {" - 1
"            process_line(&line);" - 14
"            line.clear();" - 11
"        }" - 1
"    } else {" - 5
"        for s in args.iter().skip(1) {" - 17
"            process_line(s);" - 13
"        }" - 1
"    }" - 1
"}" - 1
"" - 0
"fn uniql(buf: &str) -> usize {" - 19
"    buf.chars()" - 11
"        .filter(|c| c.is_alphanumeric() || c.is_ascii_punctuation())" - 20
"        .collect::<HashSet<_>>()" - 17
"        .len()" - 6
"}" - 1
"" - 0
"fn process_line(buf: &str) {" - 19
"    let n = uniql(buf);" - 13
"    let buf = if buf.ends_with('\n') {" - 20
"        buf.trim_end_matches('\n')" - 20
"    } else {" - 5
"        buf" - 3
"    };" - 2
"    println!("\"{buf}\" - {n} ");" - 18
"}" - 1
```

I didn't find a single Unix utility that does that, but I've found it really
helpful in some CTFs.
