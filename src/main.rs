use url_shortner::{parse_args, resolve_url, shorten_url};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (value, should_shorten) = parse_args(args);

    if should_shorten {
        println!("short: {}", shorten_url(value));
    } else {
        println!("original: {}", resolve_url(value));
    }
}
