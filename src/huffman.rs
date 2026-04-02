use crate::pqueue::PriorityQueue;
use std::collections::HashMap;
use std::cmp::Ordering;
use std::io::{Read, Write};
use std::fs::File;
use std::error::Error;

#[derive(Clone, PartialEq, Default)]
pub struct Node
{
    symbol: Option<u8>,
    freq: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>
}

type CodeTable = HashMap<u8, String>;
type HuffmanEncoded = (Vec<u8>, [u32; 256]);

impl PartialOrd for Node
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> 
    {
        self.freq.partial_cmp(&other.freq)
    }
}

impl Node
{
    pub fn new() -> Self
    {
        Node { symbol: None, freq: 0, left: None, right: None}
    }
}

fn build_freq_table(data: &[u8]) -> [u32; 256]
{
    let mut freq = [0u32; 256];

    for &b in data
    {
        freq[b as usize] += 1;
    }

    freq
}   

fn build_freq_nodes(freq: &[u32; 256]) -> Vec<Node>
{
    let mut nodes = Vec::new();

    for (i, &f) in freq.iter().enumerate()
    {
        if f > 0
        {
            nodes.push(Node {
                symbol: Some(i as u8),
                freq: f as i32,
                left: None,
                right: None,
            });
        }
    }

    nodes
}

fn huffman_encode(nodes: Vec<Node>) -> Option<Node>
{
    let arr_len = nodes.len();
    let mut pq = PriorityQueue::new(arr_len as i64);
    pq.build_heap(&nodes);

    while pq.size() > 1
    {
        let mut z = Node::new();
        let left = pq.extract_min().unwrap();
        let right = pq.extract_min().unwrap();
        z.left = Some(Box::new(left.clone()));
        z.right = Some(Box::new(right.clone()));
        z.freq = left.freq + right.freq;
        pq.insert(z);
    }
    pq.extract_min()
}

fn build_code_table(node: &Node, prefix: String, table: &mut CodeTable) 
{
    if let Some(sym) = node.symbol
    {
        table.insert(sym, prefix);
        return;
    }

    if let Some(ref left) = node.left
    {
        build_code_table(left, format!("{}0", prefix), table);
    }

    if let Some(ref right) = node.right
    {
        build_code_table(right, format!("{}1", prefix), table);
    }   
}

fn encode_bits(data: &[u8], table: &CodeTable) -> Vec<u8>
{
    let mut bits = Vec::new();
    let mut cur_byte = 0u8;
    let mut bit_count = 0;

    for &b in data
    {
        for bit in table[&b].chars()
        {
            cur_byte <<= 1;

            if bit == '1'
            {
                cur_byte |= 1;
            }

            bit_count += 1;

            if bit_count == 8
            {
                bits.push(cur_byte);
                cur_byte = 0;
                bit_count = 0;
            }
        }   
    }

    if bit_count > 0
    {
        cur_byte <<= 8 - bit_count;
        bits.push(cur_byte);
    }

    bits
}

pub fn compress(data: &[u8]) -> HuffmanEncoded
{
    let freq = build_freq_table(data);
    let nodes = build_freq_nodes(&freq);

    let root = huffman_encode(nodes).unwrap();

    let mut table = CodeTable::new();
    build_code_table(&root, "".to_string(), &mut table);

    let encoded = encode_bits(data, &mut table);

    (encoded, freq)
}

pub fn serialize(path: &str, encoded: &[u8], freq: &[u32; 256]) -> Result<(), Box<dyn Error>>
{
    let mut fdesc = File::create(path)?;

    for f in freq
    {
        fdesc.write_all(&f.to_le_bytes())?;
    }

    fdesc.write_all(encoded)?;
    Ok(())
}

fn load_file(path: &str) -> ([u32; 256], Vec<u8>) 
{
    let mut fdesc = File::open(path).unwrap();

    let mut freq = [0u32; 256];

    for i in 0..256 
    {
        let mut buf = [0u8; 4];
        fdesc.read_exact(&mut buf).unwrap();
        freq[i] = u32::from_le_bytes(buf);
    }

    let mut encoded = Vec::new();
    fdesc.read_to_end(&mut encoded).unwrap();

    (freq, encoded)
}

fn decode_bits(encoded: &[u8], root: &Node, total_symbols: usize) -> Vec<u8> 
{
    let mut result = Vec::with_capacity(total_symbols);

    let mut current = root;

    for &byte in encoded 
    {
        for i in (0..8).rev() 
        {
            let bit = (byte >> i) & 1;

            if bit == 0 
            {
                current = current.left.as_ref().unwrap();
            } else {
                current = current.right.as_ref().unwrap();
            }

            if let Some(sym) = current.symbol 
            {
                result.push(sym);
                current = root;

                if result.len() == total_symbols 
                {
                    return result;
                }
            }
        }
    }
    result
}

pub fn decompress(path: &str) -> Vec<u8>
{
    let (freq, encoded) = load_file(path);
    let nodes = build_freq_nodes(&freq);
    let root = huffman_encode(nodes).unwrap();

    let total_symbols = freq.iter().map(|&x| x as usize).sum();

    decode_bits(&encoded, &root, total_symbols)
}