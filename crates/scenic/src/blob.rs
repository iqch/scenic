use crate::{Result, err, Value};
use std::collections::BTreeMap;
const B64: &[u8;64]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blob { pub layout: String, pub count: usize, pub bytes: Vec<u8> }
impl Blob {
 pub fn to_value(&self)->Value { Value::Call("blob".into(), BTreeMap::from([("encoding".into(),Value::String("base64".into())),("layout".into(),Value::String(self.layout.clone())),("count".into(),Value::Atom(self.count.to_string())),("data".into(),Value::String(self.encode()))])) }
 pub fn from_value(value:&Value)->Result<Self>{let Value::Call(name,m)=value else{return Err(err("expected blob"));};if name!="blob"{return Err(err("expected blob"));}let string=|key:&str|match m.get(key){Some(Value::String(s))=>Ok(s.clone()),_=>Err(err(format!("missing blob {key}")))};if string("encoding")?!="base64"{return Err(err("unsupported encoding"));}let count=match m.get("count"){Some(Value::Atom(s))=>s.parse::<usize>().map_err(|_|err("invalid count"))?,_=>return Err(err("missing count"))};Self::decode(string("layout")?,count,&string("data")?)}

 pub fn from_points(points:&[[f32;2]])->Self{let mut bytes=Vec::new();for p in points{for x in p{bytes.extend(x.to_le_bytes());}}Self{layout:"f32le".into(),count:points.len(),bytes}}
 pub fn points(&self)->Result<Vec<[f32;2]>>{if self.layout!="f32le"||self.count.checked_mul(8)!=Some(self.bytes.len()){return Err(err("invalid point2f blob"));}Ok(self.bytes.chunks_exact(8).map(|c|[f32::from_le_bytes([c[0],c[1],c[2],c[3]]),f32::from_le_bytes([c[4],c[5],c[6],c[7]])]).collect())}
 pub fn encode(&self)->String{let mut s=String::new();for c in self.bytes.chunks(3){let a=c[0];let b=c.get(1).copied().unwrap_or(0);let d=c.get(2).copied().unwrap_or(0);s.push(B64[(a>>2) as usize] as char);s.push(B64[(((a&3)<<4)|(b>>4)) as usize] as char);s.push(if c.len()>1{B64[(((b&15)<<2)|(d>>6)) as usize] as char}else{'='});s.push(if c.len()>2{B64[(d&63) as usize] as char}else{'='});}s}
 pub fn decode(layout:String,count:usize,data:&str)->Result<Self>{let raw:Vec<u8>=data.bytes().filter(|b|!b.is_ascii_whitespace()).collect();if raw.len()%4!=0{return Err(err("invalid base64 length"));}let mut bytes=Vec::new();let n=raw.len()/4;for (i,c) in raw.chunks_exact(4).enumerate(){let mut v=[0u8;4];for j in 0..4{if c[j]==b'=' {if i+1!=n||j<2{return Err(err("invalid padding"));}}else{v[j]=B64.iter().position(|&x|x==c[j]).ok_or_else(||err("invalid base64"))? as u8;}}if c[2]==b'='&&c[3]!=b'=' {return Err(err("invalid padding"));}bytes.push((v[0]<<2)|(v[1]>>4));if c[2]!=b'='{bytes.push((v[1]<<4)|(v[2]>>2));}if c[3]!=b'='{bytes.push((v[2]<<6)|v[3]);}}Ok(Self{layout,count,bytes})}
}
