mod pqueue;
mod huffman;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>>
{
    let s = b"Some string";
    let (encoded, freq_table) = huffman::compress(s);

    huffman::serialize("output.huff", &encoded, &freq_table)?;

    let decoded = huffman::decompress("output.huff");

    println!("Decoded: {}", String::from_utf8(decoded)?);
    Ok(())
}