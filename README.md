# huff-rs - Test Huffman encoder and decoder, implemented in Rust

## Description
- Encodes characters into bit string using nodes and frequency table
- Serializes frequency table and encoded content into the provided file
- Reads file content, decodes in into the provided file
- Implemented using custom Min Heap

- To download and run the project:
```cmd
git clone https://github.com/enderavour/huff-rs.git
cd huff-rs

cargo run -- compress input.txt output.huff
cargo run -- decompress input.huff output.txt
```
- Contributors and improvement ideas are welcomed.