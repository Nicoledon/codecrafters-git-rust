extern crate core;

#[allow(unused_imports)]
use std::env;
#[allow(unused_imports)]
use std::fs;
use flate2::read::ZlibDecoder;
use std::fs::File;
use std::io::{self, Read};
fn decompress_object(path: &str) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    let mut decoder = ZlibDecoder::new(file);
    let mut out = Vec::new();
    decoder.read_to_end(&mut out)?;
    Ok(out)
}
fn parser(content : &str) ->&str{
   return &content[content.find('\0').unwrap()+1..];
}
fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");
    // TODO: Uncomment the code below to pass the first stage
    let args: Vec<String> = env::args().collect();
    if args[1] == "init" {
        fs::create_dir(".git").unwrap();
        fs::create_dir(".git/objects").unwrap();
        fs::create_dir(".git/refs").unwrap();
        fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();
        println!("Initialized git directory")
    } else {
       if args.get(1).unwrap() == "cat-file" && args.get(2).unwrap() == "-p" {
           let hash = args.get(3).unwrap();
           let folder = &hash[0..2];
           let file  =  &hash[2..];
           let path = format!(".git/objects/{}/{}", folder, file);
           let context = decompress_object(&path).expect("wrong path");
           print!("{}",parser(str::from_utf8(&context).unwrap()));
           // print!("{}",str::from_utf8(&context).unwrap());
       }
    }
}
