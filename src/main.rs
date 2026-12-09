extern crate core;

use std::collections::HashMap;
#[allow(unused_imports)]
use std::env;
use std::env::current_dir;
use std::fmt::format;
#[allow(unused_imports)]
use std::fs;
use flate2::read::ZlibDecoder;
use std::fs::{read_to_string, File, DirEntry, FileType};
use std::io::{self, Read};
use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::io::{Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::string;
use std::thread::current;
use sha1::{Digest, Sha1};
mod  clone;
use clone::handle_clone;
mod utility;
use utility::{git_object_hash,git_file_mode,git_object_hash_raw,parser,parser_tree,decompress_object,compress_object,walk_dir};

#[tokio::main]
async fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");
    // TODO: Uncomment the code below to pass the first stage
    let args: Vec<String> = env::args().collect();
    let path :PathBuf = std::env::current_dir().unwrap();
    let mut parent:String = String::new();
    if args[1] == "init" {
        fs::create_dir(".git").unwrap();
        fs::create_dir(".git/objects").unwrap();
        fs::create_dir(".git/refs").unwrap();
        fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();
        println!("Initialized git directory");
        return ;
    } else {
       if args.get(1).unwrap() == "cat-file" && args.get(2).unwrap() == "-p" {
           let hash = args.get(3).unwrap();
           let folder = &hash[0..2];
           let file  =  &hash[2..];
           let path = format!(".git/objects/{}/{}", folder, file);
           let context = decompress_object(&path).expect("wrong path");
           print!("{}",parser(str::from_utf8(&context).unwrap()));
       }else if args.get(1).unwrap() == "hash-object" && args.get(2).unwrap() == "-w" {
             let file = args.get(3).unwrap();
             let content = read_to_string(file).unwrap();
             let hash = git_object_hash("blob", content.as_bytes());
             let folder = &hash[0..2];
             let file  =  &hash[2..];
             let path = format!(".git/objects/{}/{}", folder, file);
             let path_buf = Path::new(&path);
             fs::create_dir_all(path_buf.parent().unwrap()).unwrap();
             let header_content = format!("blob {}\0", content.len()) + &content;
             fs::write(&path, compress_object(header_content.as_bytes()).unwrap()).expect("TODO: panic message");
             println!("{}",hash);
             
       }else if args.get(1).unwrap() == "ls-tree"  {
            if args.get(2).unwrap() == "--name-only" {
                let hash = args.get(3).unwrap();
                let folder = &hash[0..2];
                let file  =  &hash[2..];
                let path = format!(".git/objects/{}/{}", folder, file);
                let context = decompress_object(&path).expect("wrong path");
                for s in parser_tree(&context){
                    print!("{}\n", s);
                }
            }
       }else if args.get(1).unwrap() == "write-tree" {
           let text = walk_dir(path.as_path().as_ref());
           let hash = text.iter().map(|b| format!("{:02x}", b)).collect::<String>();
           println!("{}",&hash);
           // parent = hash;
       }else if args.get(1).unwrap() == "commit-tree" {
           let temp;
           let message;
           if args.get(3).unwrap() == "-p" {
               temp = args.get(4).unwrap();
               message = args.get(6).unwrap();
           } else {
               temp = &parent;
               message = args.get(4).unwrap();
           }
           let content = format!("tree {}\nparent {}
author tangzhewen <zhewensmail@gmail.com> <1234567890> <+0000>
committer <tangzhewen> <zhewensmail@gmail.com> <1234567890> <+0000>\n\n{}\n", args.get(2).unwrap(), temp, message);
           parent = git_object_hash("commit", content.as_bytes());
           println!("{}", &parent);
           let folder = &parent[0..2];
           let file = &parent[2..];
           let path = format!(".git/objects/{}/{}", folder, file);
           let path_buf = Path::new(&path);
           fs::create_dir_all(path_buf.parent().unwrap()).unwrap();
           let header_content = format!("commit {}\0", content.len()) + &content;
           fs::write(&path, compress_object(header_content.as_bytes()).unwrap()).expect("TODO: panic message");
       }else if args.get(1).unwrap() == "clone" {
           let client = reqwest::Client::new();
           let mut refs_text = client
               .get(format!("{}/info/refs?service=git-upload-pack",args.get(2).unwrap()))
               .send()
               .await
               .unwrap()
               .text()
               .await
               .unwrap();
           refs_text = refs_text[refs_text.find('\n').unwrap() + 9..].to_string();
           refs_text= refs_text[.. refs_text.find(' ').unwrap()].to_string();
           handle_clone(refs_text, &args.get(2).unwrap(), &client, & args.get(3).unwrap()).await;
       }
    }
}
