//! Scan one JSON value without interpreting or re-escaping its contents.
use crate::{err, Result};
use std::{iter::Peekable, str::Chars};
struct Scan<'a, 'b> { input: &'a mut Peekable<Chars<'b>>, raw: String }
impl Scan<'_, '_> {
    fn peek(&mut self) -> Option<char> { self.input.peek().copied() }
    fn take(&mut self) -> Result<char> { let c = self.input.next().ok_or_else(|| err("unexpected end of JSON"))?; self.raw.push(c); Ok(c) }
    fn eat(&mut self, c: char) -> Result<bool> { if self.peek() == Some(c) { self.take()?; Ok(true) } else { Ok(false) } }
    fn need(&mut self, c: char) -> Result<()> { if self.eat(c)? { Ok(()) } else { Err(err(format!("expected {c} in JSON"))) } }
    fn ws(&mut self) -> Result<()> { while matches!(self.peek(), Some(' ' | '\t' | '\r' | '\n')) { self.take()?; } Ok(()) }
    fn string(&mut self) -> Result<()> {
        self.need('"')?;
        loop { match self.take()? {
            '"' => return Ok(()),
            '\\' => match self.take()? { '"' | '\\' | '/' | 'b' | 'f' | 'n' | 'r' | 't' => {}, 'u' => { for _ in 0..4 { if !self.take()?.is_ascii_hexdigit() { return Err(err("invalid JSON unicode escape")); } } }, _ => return Err(err("invalid JSON escape")) },
            c if c < '\u{20}' => return Err(err("control character in JSON string")),
            _ => {}
        } }
    }
    fn digits(&mut self) -> Result<()> { if !matches!(self.peek(), Some('0'..='9')) { return Err(err("expected JSON digit")); } while matches!(self.peek(), Some('0'..='9')) { self.take()?; } Ok(()) }
    fn number(&mut self) -> Result<()> { self.eat('-')?; if !self.eat('0')? { self.digits()?; } if self.eat('.')? { self.digits()?; } if matches!(self.peek(), Some('e'|'E')) { self.take()?; if matches!(self.peek(), Some('+'|'-')) { self.take()?; } self.digits()?; } Ok(()) }
    fn collection(&mut self, object: bool, depth: usize) -> Result<()> {
        let end = if object { '}' } else { ']' }; self.take()?; self.ws()?; if self.eat(end)? { return Ok(()); }
        loop { if object { self.string()?; self.ws()?; self.need(':')?; self.ws()?; } self.value(depth+1)?; self.ws()?; if self.eat(end)? { return Ok(()); } self.need(',')?; self.ws()?; }
    }
    fn value(&mut self, depth: usize) -> Result<()> {
        if depth > 128 { return Err(err("JSON nesting limit")); }
        self.ws()?;
        match self.peek() { Some('{') => self.collection(true,depth), Some('[') => self.collection(false,depth), Some('"') => self.string(), Some('-'|'0'..='9') => self.number(), Some('t'|'f'|'n') => { let word = match self.peek() { Some('t') => "true", Some('f') => "false", _ => "null" }; for c in word.chars() { self.need(c)?; } Ok(()) }, _ => Err(err("expected JSON value")) }
    }
}
pub(crate) fn scan(input: &mut Peekable<Chars<'_>>) -> Result<String> {
    let mut s = Scan { input, raw: String::new() }; s.value(0)?;
    if !matches!(s.peek(), None | Some(' '|'\t'|'\r'|'\n'|';'|'}')) { return Err(err("invalid JSON property boundary")); }
    Ok(s.raw.trim_start().to_owned())
}
