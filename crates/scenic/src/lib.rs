//! Universal, application-independent scene documents.
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);
impl fmt::Display for Error { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.0) } }
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;
fn err(s: impl Into<String>) -> Error { Error(s.into()) }

/// Lossless semantic value tree; numeric spelling and unknown atoms are retained.
#[derive(Debug, Clone, PartialEq)]
pub enum Value { Atom(String), String(String), Path(String), Asset(String), Array(Vec<Value>), Tuple(Vec<Value>), Map(BTreeMap<String, Value>), Call(String, BTreeMap<String, Value>), Reference(String, String) }
#[derive(Debug, Clone, PartialEq)]
pub struct Property { pub type_name: String, pub value: Value }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Prim { pub specifier: String, pub kind: String, pub name: String, pub metadata: BTreeMap<String, Value>, pub properties: BTreeMap<String, Property>, pub children: Vec<Prim> }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Document { pub metadata: BTreeMap<String, Value>, pub roots: Vec<Prim> }
impl Document {
    pub fn find(&self, path: &str) -> Option<&Prim> { let mut nodes = &self.roots; let mut found = None; for part in path.strip_prefix('/')?.split('/') { let node = nodes.iter().find(|n| n.name == part)?; found = Some(node); nodes = &node.children; } found }
    /// Stronger opinions override weaker ones; inputs remain unchanged.
    pub fn overlay(&self, stronger: &Self) -> Self { let mut out = self.clone(); out.metadata.extend(stronger.metadata.clone()); merge(&mut out.roots, &stronger.roots); out }
}
fn merge(dst: &mut Vec<Prim>, src: &[Prim]) { for s in src { if let Some(d) = dst.iter_mut().find(|d| d.name == s.name) { if !s.kind.is_empty() { d.kind.clone_from(&s.kind); } if s.specifier != "over" { d.specifier.clone_from(&s.specifier); } d.metadata.extend(s.metadata.clone()); d.properties.extend(s.properties.clone()); merge(&mut d.children, &s.children); } else { dst.push(s.clone()); } } }
#[derive(Debug, Clone, Default)]
pub struct Schema { pub required: BTreeMap<String, String> }
#[derive(Debug, Clone, Default)]
pub struct Schemas(pub BTreeMap<String, Schema>);
impl Schemas { pub fn validate(&self, doc: &Document) -> Result<()> { fn visit(reg: &Schemas, nodes: &[Prim]) -> Result<()> { for n in nodes { if let Some(s) = reg.0.get(&n.kind) { for (name, ty) in &s.required { if n.properties.get(name).map(|p| &p.type_name) != Some(ty) { return Err(err(format!("{}: missing or invalid {name}", n.name))); } } } visit(reg, &n.children)?; } Ok(()) } visit(self, &doc.roots) } }
mod json;
mod text;
pub use text::{parse, write, write_packed};
mod packed;
mod blob;
pub use blob::Blob;
/// Application-supplied resource resolver; no implicit filesystem access.
pub trait Resolver { fn load(&self, asset: &str) -> Result<Document>; }
/// Compose explicitly ordered layers, weakest first.
pub fn compose_layers(resolver: &impl Resolver, assets: &[String], local: &Document) -> Result<Document> { let mut out = Document::default(); for asset in assets { out = out.overlay(&resolver.load(asset)?); } Ok(out.overlay(local)) }
/// Held sampling: keys are numeric frame/time values; interpolation is application-specific.
pub fn held_sample(samples: &BTreeMap<String, Value>, time: f64) -> Option<&Value> { samples.iter().filter_map(|(k,v)| { let t = k.parse::<f64>().ok()?; (t.is_finite() && t <= time).then_some((t,v)) }).max_by(|a,b| a.0.total_cmp(&b.0)).map(|(_,v)| v) }

/// ASCII identifier used for object names.
pub fn is_identifier(name: &str) -> bool {
    let mut chars = name.bytes();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') && chars.all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
pub fn unique_name(base: &str, mut occupied: impl FnMut(&str) -> bool) -> String {
    let base = if is_identifier(base) { base } else { "Object" };
    if !occupied(base) { return base.into(); }
    (1..).map(|i| format!("{base}_{i}")).find(|n| !occupied(n)).unwrap()
}
impl Document {
    pub fn validate_names(&self) -> Result<()> {
        fn visit(nodes: &[Prim]) -> Result<()> {
            let mut names = std::collections::HashSet::new();
            for n in nodes {
                if !is_identifier(&n.name) || !names.insert(&n.name) { return Err(err(format!("Invalid or duplicate prim name: {}", n.name))); }
                visit(&n.children)?;
            }
            Ok(())
        }
        visit(&self.roots)
    }
}

pub mod animation;
