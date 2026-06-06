use std::fmt;

use clap::{Parser,ValueEnum};

#[derive(Debug,Clone,ValueEnum,PartialEq)]
pub enum CharSet{
    Block,
    Chinese,
    Default,
    Emoji,
    Russian,
    Slight
}

impl fmt::Display for CharSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            CharSet::Block => "Block",
            CharSet::Chinese => "Chinese",
            CharSet::Default => "Default",
            CharSet::Emoji => "Emoji",
            CharSet::Russian => "Russian",
            CharSet::Slight => "Slight",
        };
        write!(f, "{}", label)
    }
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[arg(short='p', long)]
    pub path:String,

    #[arg(short='s',long)]
    pub height:Option<u32>,

    #[arg(short='w',long)]
    pub width:Option<u32>,

    #[arg(short = 'c', long = "charset", help = "Character set to use")]
    pub charset:CharSet
}
 
