use ara2067::*;
use std::io::{Read,Write};
use std::net::TcpListener;
fn respond(stream:&mut std::net::TcpStream,code:&str,ctype:&str,body:&str){let _=write!(stream,"HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",code,ctype,body.len(),body);}
fn serve(){let listener=TcpListener::bind(("127.0.0.1",PORT)).expect("bind"); println!("{} http://127.0.0.1:{}",AGENT,PORT);
 for stream in listener.incoming(){if let Ok(mut s)=stream{let mut buf=[0u8;8192]; let n=s.read(&mut buf).unwrap_or(0); let req=String::from_utf8_lossy(&buf[..n]).to_string();
  let first=req.lines().next().unwrap_or("").to_string(); let body=req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
  if first.starts_with("GET / "){respond(&mut s,"200 OK","text/html; charset=utf-8",PAGE);}
  else if first.starts_with("GET /api/health"){respond(&mut s,"200 OK","application/json",&format!("{{\"ok\":true,\"agente\":\"{}\",\"porta\":{}}}",AGENT,PORT));}
  else if first.starts_with("GET /api/demo"){respond(&mut s,"200 OK","application/json",&result_json(&demo()));}
  else if first.starts_with("POST /api/assess"){respond(&mut s,"200 OK","application/json",&result_json(&assess_from_json(&body)));}
  else{respond(&mut s,"404 Not Found","application/json","{\"error\":\"not found\"}");}}}}
fn main(){let raw:Vec<String>=std::env::args().skip(1).collect(); let mut args=Vec::new(); let mut skip=false;
 for x in raw{if skip{skip=false;continue;} if x=="--lang"{skip=true;continue;} args.push(x);}
 match args.get(0).map(|s|s.as_str()).unwrap_or("demo"){
  "--version"|"version"=>println!("{} 1.0.0",AGENT),
  "demo"=>println!("{}",demo_text()),
  "grafico"=>{if let Some(p)=args.get(1){std::fs::write(p,grafico()).unwrap();}else{print!("{}",grafico());}}
  "serve"=>serve(),
  "assess"=>{let j=std::fs::read_to_string(&args[1]).expect("read example"); println!("{}",result_json(&assess_from_json(&j)));}
  _=>{eprintln!("Usage: demo | assess <file.json> | grafico [path] | serve | --version"); std::process::exit(2);}}}
