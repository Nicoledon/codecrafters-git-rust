use std::collections::HashMap;
use std::fmt::format;
use std::fs;
use std::io::Read;
use std::path::Path;
use bytes::Bytes;
use flate2::bufread::ZlibDecoder;
use reqwest::{Client, Response};
use crate::utility::{compress_object, decompress_object, git_object_hash, parser};
pub fn restore_file_helper(path:&str, file_dir :&str , root :&str){
    let mut bytes: Vec<u8> = decompress_object(path).unwrap();
    let  mut pos =
        bytes.iter().position(|&x| x == b'\0').unwrap() + 1;
    bytes  = bytes[pos..].to_vec();
    while let Some(i) = bytes.iter().position(|&x| x == b' ') {
          let space = bytes.iter().position(|&x| x == b' ').unwrap();
          let mode = bytes[..space].to_vec();
          let zero  =  bytes.iter().position(|&x| x == b'\0').unwrap();
          let name:String = String::from_utf8(bytes[space + 1 .. zero].to_vec()).unwrap();
          let byte_sha = bytes[zero + 1 .. zero + 21].to_vec();
          let file_path:String= byte_sha
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();
        bytes = bytes[zero+21..].to_vec();
        let folder = &file_path[0..2];
        let file = &file_path[2..];
        println!("{}",name);
        let dir = format!("{}/{}", file_dir, name);
        let path_buf = Path::new(&dir);
        println!("{}",dir);
        if mode == *"100644".as_bytes()  || mode == *"100755".as_bytes(){
            let path = format!("{}/.git/objects/{}/{}",root, folder, file);
            println!("{}",path);
            let mut context = decompress_object(&path).expect("wrong path");
            //TODO : add more path//
            context= context[context.iter().position(|&x| x == b'\0').unwrap()+1..].to_vec();
            fs::write(format!("{}/{}", file_dir, name), &context).expect("cannot write");
        }else if mode == *"40000".as_bytes() {
            fs::create_dir_all(path_buf).unwrap();
            println!("{}",file_path);
            let folder = &file_path[0..2];
            let file = &file_path[2..];
            let path = format!("{}/.git/objects/{}/{}",file_dir, folder, file);
            restore_file_helper(&path, &format!("{}/{}", file_dir, name),root);
        }
    }
}
pub fn restore_file(sha :&str , file_dir : &str){
    let folder = &sha[0..2];
    let file = &sha[2..];
    let path = format!("{}/.git/objects/{}/{}",file_dir,
        folder, file);
    restore_file_helper(path.as_str(),file_dir,file_dir);
}
pub async fn handle_clone(sha:String, url:&str, client: &Client,file_dir:&str) {
    let body = format!("0032want {}\n00000009done\n", sha);
    let mut  pack_resp = client
        .post(format!("{}/git-upload-pack",url))
        .header("Content-Type", "application/x-git-upload-pack-request")
        .body(body)
        .send()
        .await
        .unwrap()
        .bytes()
        .await
        .unwrap().to_vec();
    let pos =  pack_resp.iter().position(|&b| b == b'\n').unwrap() + 1;
    let header = pack_resp[pos..pos +4].to_vec();
    let version = u32::from_be_bytes(pack_resp[pos+4..pos+8].try_into().unwrap());
    let numbers = u32::from_be_bytes(pack_resp[pos+8..pos+12].try_into().unwrap());
    pack_resp = pack_resp[pos+12..].to_vec();
    assert_eq!(header,"PACK".as_bytes().to_vec());
    assert_eq!(version,2);
    let mut index = 0;
    for i in 0..numbers{
        // let mut sum  = 0 ;
        // let mut cnt = 1;
        let mut head:u8 = pack_resp[index];
        let mut base_sha1_bytes :String  = String::new();
        let types = (head & (0b111 << 4)) >> 4;
        // sum += head & (0b1111);
        while head & (1 << 7) != 0 {
            index += 1;
            head = pack_resp[index];
            // sum += (head & 0b1111111 ) << ( 4 + (cnt -1) *7) ;
            // cnt += 1;
        }
        index += 1;
        if types == 7{
            base_sha1_bytes = pack_resp[index .. index+20].to_vec()
                .iter()
                .map(|b| format!("{:02x}", b))
                .collect();
            index = index+20;

        }
        let mut decoder = ZlibDecoder::new(&pack_resp[index..]);
        let mut decompressed = Vec::new();
        decoder.read_to_end(&mut decompressed).unwrap();
        index += decoder.total_in() as usize;
        match types {
            1 =>{
                let parent = git_object_hash("commit",decompressed.as_slice());
                // println!("{}", &parent);
                let folder = &parent[0..2];
                let file = &parent[2..];
                let path = format!("{}/.git/objects/{}/{}",file_dir,folder, file);
                let path_buf = Path::new(&path);
                fs::create_dir_all(path_buf.parent().unwrap()).unwrap();
                let mut header_content = format!("commit {}\0", decompressed.len()).as_bytes().to_vec() ;
                header_content.extend_from_slice(&decompressed);
                fs::write(&path, compress_object(&*header_content).unwrap()).expect("TODO: panic message");
            }
            2 =>{
                let parent = git_object_hash("tree",decompressed.as_slice());
                // println!("{}", &parent);
                let folder = &parent[0..2];
                let file = &parent[2..];
                let path = format!("{}/.git/objects/{}/{}", file_dir,folder, file);
                let path_buf = Path::new(&path);
                fs::create_dir_all(path_buf.parent().unwrap()).unwrap();
                let mut header_content = format!("tree {}\0", decompressed.len()).as_bytes().to_vec() ;
                header_content.extend_from_slice(&decompressed);
                fs::write(&path, compress_object(&*header_content).unwrap()).expect("TODO: panic message");
            },
            3=>{
                let parent = git_object_hash("blob",decompressed.as_slice());
                // println!("{}", &parent);
                let folder = &parent[0..2];
                let file = &parent[2..];
                let path = format!("{}/.git/objects/{}/{}",file_dir,folder, file);
                let path_buf = Path::new(&path);
                fs::create_dir_all(path_buf.parent().unwrap()).unwrap();
                let mut header_content = format!("blob {}\0", decompressed.len()).as_bytes().to_vec() ;
                header_content.extend_from_slice(&decompressed);
                fs::write(&path, compress_object(&*header_content).unwrap()).expect("TODO: panic message");
            }
            _=>{
                // while head & (1 << 7) != 0 {
                //     index += 1;
                // }
                // index += 1;
                // while head & (1 << 7) != 0 {
                //     index += 1;
                // }
                // index += 1;
                println!("7:sha1 :{}",base_sha1_bytes);
                let path = format!("{}/.git/objects/{}/{}",file_dir,&base_sha1_bytes[0..2], &base_sha1_bytes[2..]);
                let mut words = decompress_object(&path).unwrap();
                let content = words[words.iter().position(|&b| b == b'\0').unwrap()+1..].to_vec();
                words = words[..words.iter().position(|&b| b == b' ').unwrap()].to_vec();
                let file_type= String::from_utf8(words).unwrap();
                let mut new_content:Vec<u8>= Vec::new();
                let mut iter = decompressed.iter();
                while iter.next().unwrap() & (1<< 7) != 0{
                }
                while iter.next().unwrap() & (1<< 7) != 0{
                }
                while let Some(byte) = iter.next(){
                      let mut offset:usize = 0;
                      let mut size:usize = 0;
                      if byte &0x80 !=0 {
                          if byte & 0x01 !=0 {
                              offset += *iter.next().unwrap() as usize;
                          }
                          if byte & 0x02 !=0 {
                              offset += (*iter.next().unwrap() << 8) as usize;
                          }
                          if byte & 0x04 !=0 {
                              offset += (*iter.next().unwrap() << 16) as usize;
                          }
                          if byte & 0x08 !=0 {
                              offset += (*iter.next().unwrap() << 24) as usize;
                          }
                          if byte & 0x10 !=0 {
                              size += (*iter.next().unwrap()) as usize;
                          }
                          if byte & 0x20 !=0 {
                               size += (iter.next().unwrap() << 8) as usize;
                          }
                          if byte & 0x40 !=0 {
                              size += (iter.next().unwrap() << 16) as usize;
                          }
                          new_content.extend_from_slice(&content[offset ..offset +size ]);
                      }else{
                         let len = (byte & 0x7f) as usize;
                          for i in 0..len{
                              new_content.push(*iter.next().unwrap());
                          }
                      }
                }
                match file_type.as_str(){
                    "tree"=>{
                        let parent = git_object_hash("tree",new_content.as_slice());
                        // println!("{}", &parent);
                        let folder = &parent[0..2];
                        let file = &parent[2..];
                        let path = format!("{}/.git/objects/{}/{}",file_dir,folder, file);
                        let path_buf = Path::new(&path);
                        fs::create_dir_all(path_buf.parent().unwrap()).unwrap();
                        let mut header_content = format!("blob {}\0", new_content.len()).as_bytes().to_vec() ;
                        header_content.extend_from_slice(&new_content);
                        fs::write(&path, compress_object(&*header_content).unwrap()).expect("TODO: panic message");
                    }
                    "blob"=>{
                    println!("file_type: {}",file_type);
                        let parent = git_object_hash("blob",new_content.as_slice());
                        println!("parent: {}",parent);
                        let folder = &parent[0..2];
                        let file = &parent[2..];
                        let path = format!("{}/.git/objects/{}/{}",file_dir,folder, file);
                        let path_buf = Path::new(&path);
                        fs::create_dir_all(path_buf.parent().unwrap()).unwrap();
                        let mut header_content = format!("blob {}\0", new_content.len()).as_bytes().to_vec() ;
                        header_content.extend_from_slice(&new_content);
                        fs::write(&path, compress_object(&*header_content).unwrap()).expect("TODO: panic message");
                    }
                    _=>{
                        panic!("{}",file_type)
                    }
                }
            }
        }
    }
        let folder = &sha[0..2];
        let file = &sha[2..];
        let path = format!("{}/.git/objects/{}/{}",file_dir,folder, file);
        let mut bytes = decompress_object(&path).unwrap();
        bytes = bytes[bytes.iter().position(|&b| b == b'\0').unwrap()..].to_vec();
        bytes  =  bytes[bytes.iter().position(|&b| b == b' ').unwrap()+1..].to_vec();
        let file_path = bytes[..bytes.iter().position(|&b| b == b'\n').unwrap()].to_vec();
        restore_file(&String::from_utf8(file_path).unwrap(), file_dir);
}
