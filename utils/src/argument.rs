use std::env::Args;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    #[default]
    First = 1,
    Second = 2,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ParsePartArgError;

impl core::fmt::Display for ParsePartArgError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("invalid argument '--part \"1\" | \"2\" | \"first\" | \"second\"'")
    }
}

impl std::error::Error for ParsePartArgError {}

impl Part {
    pub fn from_arg(arg: &str) -> Result<Self, ParsePartArgError> {
        match arg {
            "1" | "first" => Ok(Self::First),
            "2" | "second" => Ok(Self::Second),
            _ => Err(ParsePartArgError),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Config {
    pub part: Part,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArgType {
    None,
    Part,
}

pub fn parse_args(args: Args) -> Config {
    let mut config = Config::default();

    let mut prev = ArgType::None;
    for arg in args.skip(1) {
        match prev {
            ArgType::None => {
                if ["--part", "-p"].contains(&arg.as_str()) {
                    prev = ArgType::Part;
                }
            }
            ArgType::Part => {
                config.part = Part::from_arg(&arg).unwrap();
                prev = ArgType::None;
            }
        }
    }

    config
}
