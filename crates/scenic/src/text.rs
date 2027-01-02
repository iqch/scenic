use crate::{Document, Prim, Property, Value, Result, err, is_identifier};
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq)]
enum T { Word(String), Str(String), Path(String), Asset(String), P(char), Json(String) }
fn lex(s: &str) -> Result<Vec<T>> { let mut c = s.chars().peekable(); let mut out = Vec::new(); while let Some(x) = c.next() { match x { x if x.is_whitespace() => {}, '#' => { for y in c.by_ref() { if y == '\n' { break; } } }, '"' | '<' | '@' => { let end = if x == '<' { '>' } else { x }; let mut v = String::new(); let mut closed = false; while let Some(y) = c.next() { if y == end { closed = true; break; } if y == '\\' && x == '"' { v.push(match c.next().ok_or_else(|| err("unfinished escape"))? { 'n'=>'\n', 'r'=>'\r', 't'=>'\t', '"'=>'"', '\\'=>'\\', _=>return Err(err("unknown escape")) }); } else { v.push(y); } } if !closed { return Err(err("unclosed literal")); } out.push(match x { '"'=>T::Str(v), '<'=>T::Path(v), _=>T::Asset(v) }); }, '=' => { let json = matches!(out.as_slice(), [.., T::Word(ty), T::Str(_) | T::Word(_)] if ty == "json"); out.push(T::P(x)); if json { out.push(T::Json(crate::json::scan(&mut c)?)); } }, '{'|'}'|'['|']'|'('|')'|','|':'|';' => out.push(T::P(x)), _ => { let mut v = String::from(x); while let Some(&y) = c.peek() { if y.is_whitespace() || "{}[]()=,:;\"<>@#".contains(y) { break; } v.push(y); c.next(); } out.push(T::Word(v)); } } } Ok(out) }
struct P { t: Vec<T>, i: usize }
impl P {
 fn peek(&self)->Option<&T>{self.t.get(self.i)}
 fn next(&mut self)->Result<T>{let t=self.peek().cloned().ok_or_else(||err("unexpected end"))?; self.i+=1; Ok(t)}
 fn eat(&mut self,c:char)->bool{if self.peek()==Some(&T::P(c)){self.i+=1;true}else{false}}
 fn need(&mut self,c:char)->Result<()>{if self.eat(c){Ok(())}else{Err(err(format!("expected {c} at token {}",self.i)))}}
 fn word(&mut self)->Result<String>{match self.next()?{T::Word(s)|T::Str(s)=>Ok(s),_=>Err(err("expected name"))}}
 fn map(&mut self,end:char,depth:usize)->Result<BTreeMap<String,Value>>{let mut m=BTreeMap::new();while !self.eat(end){let k=self.word()?;if !self.eat('='){self.need(':')?;}let v=self.value(depth+1)?;if m.insert(k,v).is_some(){return Err(err("duplicate map key"));}self.eat(',');self.eat(';');}Ok(m)}
 fn value(&mut self,depth:usize)->Result<Value>{if depth>128{return Err(err("nesting limit"));} Ok(match self.next()?{T::Str(s)=>Value::String(s),T::Path(s)=>Value::Path(s),T::Asset(s)=>{if matches!(self.peek(),Some(T::Path(_))){if let T::Path(p)=self.next()?{Value::Reference(s,p)}else{return Err(err("expected path"));}}else{Value::Asset(s)}},T::Word(s)=>{if self.eat('('){Value::Call(s,self.map(')',depth)?)}else{Value::Atom(s)}},T::P('{')=>Value::Map(self.map('}',depth)?),T::P(c @ ('['|'('))=>{let end=if c=='['{']'}else{')'};let mut v=Vec::new();while !self.eat(end){v.push(self.value(depth+1)?);if self.eat(end){break;}self.need(',')?;}if c=='['{Value::Array(v)}else{Value::Tuple(v)}},_=>return Err(err("expected value"))})}
 fn prim(&mut self,depth:usize)->Result<Prim>{if depth>128{return Err(err("prim nesting limit"));}let specifier=self.word()?;if !matches!(specifier.as_str(),"def"|"over"|"class"){return Err(err("expected prim specifier"));}let kind=if matches!(self.peek(),Some(T::Str(_))){String::new()}else{self.word()?};let name=self.word()?;if !is_identifier(&name) {return Err(err("invalid prim name"));}let metadata=if self.eat('('){self.map(')',0)?}else{BTreeMap::new()};self.need('{')?;let mut p=Prim{specifier,kind,name,metadata,..Prim::default()};while !self.eat('}'){if matches!(self.peek(),Some(T::Word(s)) if matches!(s.as_str(),"def"|"over"|"class")){let n=self.prim(depth+1)?;if p.children.iter().any(|c|c.name==n.name){return Err(err("duplicate prim"));}p.children.push(n);}else{let mut ty=self.word()?;if self.eat('['){self.need(']')?;ty.push_str("[]");}let name=self.word()?;self.need('=')?;let value=if ty=="json" { match self.next()? { T::Json(raw)=>Value::String(raw), _=>return Err(err("expected JSON property")) } } else { self.value(0)? };let value=crate::packed::unpack(&ty,value)?;if p.properties.insert(name,Property{type_name:ty,value}).is_some(){return Err(err("duplicate property"));}self.eat(';');}}Ok(p)}
}
pub fn parse(s:&str)->Result<Document>{if s.lines().next().map(str::trim)!=Some("#scenic 1.0"){return Err(err("expected #scenic 1.0"));}let mut p=P{t:lex(s)?,i:0};let metadata=if p.eat('('){p.map(')',0)?}else{BTreeMap::new()};let mut roots:Vec<Prim>=Vec::new();while p.peek().is_some(){let n=p.prim(0)?;if roots.iter().any(|r|r.name==n.name){return Err(err("duplicate root"));}roots.push(n);}Ok(Document{metadata,roots})}
fn quote(s:&str)->String{format!("\"{}\"",s.replace('\\',"\\\\").replace('"',"\\\"").replace('\n',"\\n").replace('\r',"\\r").replace('\t',"\\t"))}
fn map(m:&BTreeMap<String,Value>)->String{m.iter().map(|(k,v)|format!("{} = {}",quote(k),val(v))).collect::<Vec<_>>().join(", ")}
fn val(v:&Value)->String{match v{Value::Atom(s)=>s.clone(),Value::String(s)=>quote(s),Value::Path(s)=>format!("<{s}>"),Value::Asset(s)=>format!("@{s}@"),Value::Reference(a,p)=>format!("@{a}@<{p}>"),Value::Array(v)=>format!("[{}]",v.iter().map(val).collect::<Vec<_>>().join(", ")),Value::Tuple(v)=>format!("({})",v.iter().map(val).collect::<Vec<_>>().join(", ")),Value::Map(m)=>format!("{{{}}}",map(m)),Value::Call(n,m)=>format!("{n}({})",map(m))}}
// Preserve legacy names that cannot be represented as a single bare token.
fn property_name(s:&str)->String {
    if !s.is_empty() && !s.chars().any(|c| c.is_whitespace() || "{}[]()=,:;\"<>@#".contains(c)) { s.to_owned() } else { quote(s) }
}
fn property_value(p:&Property,packed:bool)->String { if packed { if let Some(blob)=crate::packed::pack(&p.type_name,&p.value) { return val(&blob); } } if p.type_name=="json[]" { return json_value(&p.value); } if p.type_name=="json" { if let Value::String(raw)=&p.value { return raw.clone(); } } val(&p.value) }
fn prim(out:&mut String,p:&Prim,depth:usize,packed:bool){let pad="    ".repeat(depth);out.push_str(&format!("{pad}{} {} {}",p.specifier,p.kind,quote(&p.name)));if !p.metadata.is_empty(){out.push_str(&format!(" ({})",map(&p.metadata)));}out.push_str(&format!("\n{pad}{{\n"));for (k,v) in &p.properties{out.push_str(&format!("{pad}    {} {} = {}\n",v.type_name,property_name(k),property_value(v,packed)));}for c in &p.children{prim(out,c,depth+1,packed);}out.push_str(&format!("{pad}}}\n"));}
fn write_impl(d:&Document,packed:bool)->String{let mut out=String::from("#scenic 1.0\n");if !d.metadata.is_empty(){out.push_str(&format!("({})\n",map(&d.metadata)));}for p in &d.roots{prim(&mut out,p,0,packed);}out}

/// Write ordinary readable numeric arrays.
pub fn write(d:&Document)->String { write_impl(d,false) }
/// Write supported numeric arrays as typed little-endian blobs.
pub fn write_packed(d:&Document)->String { write_impl(d,true) }

pub(crate) fn animation_object(raw:&str)->Result<Value>{
    let mut parser=P{t:lex(raw)?,i:0};
    let v=parser.value(0)?;
    if parser.peek().is_some(){return Err(err("extra data after animation key"));}
    Ok(v)
}
pub(crate) fn json_value(v:&Value)->String{
    match v {
        Value::Map(m)=>format!("{{{}}}",m.iter().map(|(k,v)|format!("{}:{}",quote(k),json_value(v))).collect::<Vec<_>>().join(",")),
        Value::Array(a)=>format!("[{}]",a.iter().map(json_value).collect::<Vec<_>>().join(",")),
        _=>val(v),
    }
}
