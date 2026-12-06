extern crate core;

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
fn git_object_hash_raw(obj_type: &str, content: &[u8]) -> [u8; 20] {
    let mut hasher = Sha1::new();
    hasher.update(format!("{} {}\0", obj_type, content.len()).as_bytes());
    hasher.update(content);
    hasher.finalize().into()
}
fn git_object_hash(obj_type: &str, content: &[u8]) -> String {
    let raw = git_object_hash_raw(obj_type, content);
    raw.iter().map(|b| format!("{:02x}", b)).collect()
}
fn decompress_object(path: &str) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    let mut decoder = ZlibDecoder::new(file);
    let mut out = Vec::new();
    decoder.read_to_end(&mut out)?;
    Ok(out)
}
fn compress_object(raw_data :&[u8]) -> io::Result<Vec<u8>> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(raw_data)?;
    encoder.finish()
}
fn parser(content : &str) ->&str{
   return &content[content.find('\0').unwrap()+1..];
}
fn git_file_mode(path: &Path) -> io::Result<&'static str> {
    let metadata = fs::symlink_metadata(path)?;
    let mode = metadata.permissions().mode();
    if mode & 0o111 != 0 {
        Ok("100755")
    } else {
        Ok("100644")
    }
}
fn walk_dir (path :&Path)->[u8;20]{
    let mut entries: Vec<DirEntry> = fs::read_dir(path).unwrap()
        .collect::<Result<Vec<_>, io::Error>>().unwrap();
    entries.sort_by_key(|entry| entry.file_name());
    let mut content:Vec<u8> = Vec::new();
    for entry in entries{
        if entry.file_name() == ".git"{
            continue;
        } else if entry.file_type().unwrap().is_file(){
              let mode = git_file_mode(entry.path().as_path()).unwrap();
              content.extend_from_slice(mode.as_bytes());
              content.push(b' ');
            content.extend_from_slice(entry.file_name().as_encoded_bytes());
            content.push(0);

            let file_content: Vec<u8> = std::fs::read(entry.path()).unwrap();
            let raw_hash: [u8; 20] = git_object_hash_raw("blob", &file_content);
            let hash: String = git_object_hash("blob", &file_content);
            content.extend_from_slice(&raw_hash);
              let folder = &hash[0..2];
              let file  =  &hash[2..];
              let path = format!(".git/objects/{}/{}", folder, file);
              let path_buf = Path::new(&path);
              fs::create_dir_all(path_buf.parent().unwrap()).unwrap();
              let mut temp = format!("blob {}\0",file_content.len()).as_bytes().to_vec();
              temp.extend_from_slice(&file_content);
              fs::write(path, compress_object(&temp).unwrap()).expect("TODO: panic message");
        }else if entry.file_type().unwrap().is_dir(){
            let text = walk_dir(&entry.path());
            content.extend_from_slice("40000".as_bytes());
            content.push(b' ' );
            content.extend_from_slice(entry.file_name().as_encoded_bytes());
            content.push(0);
            content.extend_from_slice(text.as_slice());
        }
    }
    let mut header_content_vev = format!("tree {}\0", content.len()).as_bytes().to_vec();
    header_content_vev.extend_from_slice(content.as_slice());
    let hash = git_object_hash("tree", content.as_slice());
    let raw_hash: [u8; 20] = git_object_hash_raw("tree", content.as_slice());
    let folder = &hash[0..2];
    let file  =  &hash[2..];
    let path = format!(".git/objects/{}/{}", folder, file);
    let path_buf = Path::new(&path);
    fs::create_dir_all(path_buf.parent().unwrap()).unwrap();
    fs::write(path, compress_object(header_content_vev.as_slice()).unwrap()).expect("TODO: panic message");
    return raw_hash;
}
fn parser_tree(content:& Vec<u8>)->Vec<String>{
    let mut contexts = Vec::new();
    if let Some(pos) = content.iter().position(|&b| b == b'\0'){
         let mut content_mut = content[pos + 1..].to_vec();
        while let Some(pos) = content_mut.iter().position(|&b| b == b'\0'){
            let s  = content_mut.iter().position(|&b| b == b' ').unwrap();
            contexts.push(String::from_utf8(content_mut[s+1..pos].to_vec()).unwrap());
            content_mut = content_mut[pos + 1..].to_vec();
        }
    }
    return contexts;
}

fn main() {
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
        println!("Initialized git directory")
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
           let temp ;
           let message;
           if args.get(3).unwrap() == "-p"{
               temp = args.get(4).unwrap();
               message = args.get(6).unwrap();
           }else{
               temp = &parent;
               message = args.get(4).unwrap();
           }
           let  content = format!("tree {}\nparent {}
author tangzhewen <zhewensmail@gmail.com> <1234567890> <+0000>
committer <tangzhewen> <zhewensmail@gmail.com> <1234567890> <+0000>\n\n{}\n",args.get(2).unwrap(),temp,message);
           parent = git_object_hash("commit", content.as_bytes());
           println!("{}",&parent);
           let folder = &parent[0..2];
           let file  =  &parent[2..];
           let path = format!(".git/objects/{}/{}", folder, file);
           let path_buf = Path::new(&path);
           fs::create_dir_all(path_buf.parent().unwrap()).unwrap();
           let header_content = format!("commit {}\0", content.len()) + &content;
           fs::write(&path, compress_object(header_content.as_bytes()).unwrap()).expect("TODO: panic message");
       }
    }
}
