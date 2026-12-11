use befli::{Core, ErrorsTypes, Value};
use colors_rs::Color;
use equ::Core as eCore;
use reqwest::{self, StatusCode};
use tokio;

#[tokio::main]
async fn main() {
    let mut flags = befli::new();
    let name = flags
        .add("--search")
        .add_alias("-s")
        .set_bio("Search by username")
        .set_value(1)
        .key();

    match flags.parse(&name) {
        Ok(v) => get(&v[0]).await,
        Err(e) => match e.types {
            ErrorsTypes::None => {}
            _ => println!("{}", e.value),
        },
    }

    flags.gen_help(befli::Colors::Red);
}

async fn get(name: &str) {
    let file = equ::new("/usr/share/for-u/url.dat").load().unwrap();
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0")
        .build()
        .unwrap();

    for (n, v) in file {
        let mut vt = match v {
            equ::Types::String(v) => v,
            equ::Types::Vector(_) => continue,
        };

        vt.push_str(name);

        match client.get(&vt).send().await {
            Ok(v) => match v.status() {
                StatusCode::OK => println!("{}: {}", n.red(), vt.underlined()),
                _ => continue,
            },
            Err(_) => continue,
        }
    }
}
