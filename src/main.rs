mod pqueue;
mod huffman;
use std::error::Error;
use std::fs::{self, File};
use std::env;
use std::io::Write;
use std::process::exit;

fn main() -> Result<(), Box<dyn Error>>
{
    let args = env::args().collect::<Vec<_>>();

    if args.len() < 4
    {
        eprintln!("Error: Not enough arguments provided");
        exit(-1);
    }

    let action = &args[1];
    let input_fname = &args[2];
    let output_fname = &args[3];

    match action.as_str()
    {
        "compress" => {
            let content = fs::read_to_string(input_fname)?;
            let (encoded, freq_table) = huffman::compress(content.as_bytes());
            huffman::serialize(&output_fname, &encoded, &freq_table)?;
        }
        "decompress" => {   
            let decoded = huffman::decompress(&input_fname);
            let mut out_f = File::create(output_fname)?;
            out_f.write_all(String::from_utf8(decoded).unwrap().as_bytes())?;
        }
        _ => {
            eprintln!("Error: Unrecognizable option provided");
            exit(-1);
        }
    }
    Ok(())
}