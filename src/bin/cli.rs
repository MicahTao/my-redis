// use mini_redis::{client, DEFAULT_PORT};
use my_redis::{client, DEFAULT_PORT};
use bytes::Bytes;

use std::num::ParseIntError;
use std::str;
use std::time::Duration;
use structopt::StructOpt;


#[derive(StructOpt, Debug)]
#[structopt(name = "mini-redis-cli", version = env!("CARGO_PKG_VERSION"), author = env!("CARGO_PKG_AUTHORS"), about = "A simple cli for mini-redis")]
struct Cli {
    #[structopt(subcommand)]
    command: Command,

    #[structopt(name = "hostname", long = "--host", default_value = "127.0.0.1")]
    host: String,

    #[structopt(name = "port", long = "--port", default_value = DEFAULT_PORT)]
    port: String,
}

#[derive(StructOpt, Debug)]
enum Command {
    Get { 
        key: String 
    },
    Set { 
        key: String, 

        #[structopt(parse(from_str = bytes_from_str))]
        value: Bytes,

        #[structopt(long = "expire", parse(try_from_str = duration_from_str))]
        expire: Option<Duration>,
    },
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> mini_redis::Result<()> { 
    tracing_subscriber::fmt::init();

    let cli = Cli::from_args();
     
    let addr = format!("{}:{}", cli.host, cli.port);

    let mut client = client::connect(&addr).await?;

    match cli.command {
        Command::Get { key } => {
            if let Some(value) = client.get(&key).await? {
                if let Ok(string) = str::from_utf8(&value) {
                    println!("\"{}\"", string);
                } else {
                    println!("{:?}", value);
                }
            } else {
                println!("(nil)");
            }
        }
        Command::Set { key, value, expire: None } => {
            client.set(&key, value).await?;
            println!("OK");
        }
        Command::Set { key, value, expire: Some(expire) } => {
            client.set_expires(&key, value, expire).await?;
            println!("OK");
        }
    }
    Ok(())
}

fn duration_from_str(src: &str) -> Result<Duration, ParseIntError> {
    let ms = src.parse::<u64>()?;
    Ok(Duration::from_millis(ms))
}

fn bytes_from_str(src: &str) -> Bytes {
    // let num = src.parse::<u64>()?;
    // Ok(Bytes::from(num.to_be_bytes().to_vec()))
    Bytes::from(src.to_string())
}