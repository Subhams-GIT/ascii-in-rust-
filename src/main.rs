use ascii::cli::{Args, CharSet};
use clap::{Parser};
use ascii::pattern;

fn main() {
    let args=Args::parse();
    println!("{:?}",args);
    let charset=Some(args.charset);
    let width=match args.width{
        Some(width)=>width,
        None=>100,
    };
    let height=match args.height{
        Some(height)=>height,
        None=>100,
    };

    match charset{
        Some(CharSet::Block)=>pattern::pattern(CharSet::Block,args.path, width,height),
        Some(CharSet::Chinese)=>pattern::pattern(CharSet::Chinese,args.path, width, height),
        Some(CharSet::Default)=>pattern::pattern(CharSet::Default,args.path, width, height),
        Some(CharSet::Emoji)=>pattern::pattern(CharSet::Emoji,args.path, width, height),
        Some(CharSet::Russian)=>pattern::pattern(CharSet::Russian,args.path, width, height),
        Some(CharSet::Slight)=>pattern::pattern(CharSet::Slight,args.path, width, height),
        None=>println!("none")
    }
    
}   
