use rand::distr::{Alphanumeric, SampleString};
use std::fs::OpenOptions;
use std::io::Write;

pub const BASE_URL: &str = "https://short.url";
const LINKS_FILE: &str = "links.txt";

pub fn is_url(s: &str) -> bool {
    (s.starts_with("http://") || s.starts_with("https://")) && !s.contains(' ')
}

pub fn parse_args(args: Vec<String>) -> (String, bool) {
    if args.len() == 2 && args[0] == "--link" {
        (extract_short_code(&args[1]), false)
    } else if args.len() == 1 && is_url(&args[0]) {
        (args[0].clone(), true)
    } else {
        panic!("Usage: <url>  |  --link <short_code>");
    }
}

pub fn extract_short_code(input: &str) -> String {
    let prefix = format!("{}/", BASE_URL);
    if let Some(code) = input.strip_prefix(&prefix) {
        code.to_string()
    } else {
        input.to_string()
    }
}

pub fn shorten_url(url: String) -> String {
    let code = make_short_code();
    save_link(&code, &url);
    format!("{}/{}", BASE_URL, code)
}

pub fn make_short_code() -> String {
    Alphanumeric.sample_string(&mut rand::rng(), 6)
}

pub fn save_link(short: &str, url: &str) {
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(LINKS_FILE)
        .unwrap();
    writeln!(f, "{}|{}", short, url).unwrap();
}

pub fn resolve_url(short: String) -> String {
    let data = std::fs::read_to_string(LINKS_FILE).expect("links.txt not found");

    for line in data.lines() {
        if let Some((code, url)) = line.split_once('|') {
            if code == short {
                return url.to_string();
            }
        }
    }

    panic!("short code not found: {}", short);
}
