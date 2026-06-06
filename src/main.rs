use ascii::cli::{Args, CharSet};
use clap::{Parser};
use ascii::char_set;

fn main() {
    let args=Args::parse();
    println!("{:?}",args);
    let charset=Some(args.charset);

    match charset{
        Some(CharSet::Block)=>println!("block"),
        Some(CharSet::Chinese)=>println!("chinese"),
        Some(CharSet::Default)=>println!("default"),
        Some(CharSet::Emoji)=>println!("emoji"),
        Some(CharSet::Russian)=>println!("russian"),
        Some(CharSet::Slight)=>println!("slight"),
        None=>println!("none")
    }
}   
