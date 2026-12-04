use std::io::{self, Write};

fn main() {
    let stdout = io::stdout();
    let mut out = io::BufWriter::with_capacity(1 << 20, stdout.lock()); // 1 МБ буфер
    let chunk = b"3.14".repeat(4096);

    loop {
        out.write_all(&chunk).unwrap();
        // flush не нужен — BufWriter сбросит сам, когда наберётся 1 МБ
    }
}
