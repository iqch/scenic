//! Numeric attribute animation. Resolve once, then sample the compiled tracks.
use crate::{Document,Prim,Property,Result,Value,err,text};
use std::collections::BTreeMap;
type Fields=BTreeMap<String,Value>;
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Interpolation {Hold,Linear,Bezier}
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Infinity {Hold,Slope}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Key {
    pub time:f64,pub value:f64,pub split:bool,pub interpolation:Interpolation,
    pub incoming:[f64;2],pub outgoing:[f64;2],
}
impl Key {
    pub fn linear(time:f64,value:f64)->Self{
        Self{time,value,split:false,interpolation:Interpolation::Linear,incoming:[-1.,0.],outgoing:[1.,0.]}
    }
}
#[derive(Clone,Debug,PartialEq)]
pub struct Track {pub keys:Vec<Key>,pub pre:Infinity,pub post:Infinity,pub discrete:bool}
impl Default for Track {
    fn default()->Self{Self{keys:Vec::new(),pre:Infinity::Hold,post:Infinity::Hold,discrete:false}}
}
#[derive(Clone,Debug,PartialEq)]
pub struct Attribute {pub base:Vec<f64>,pub tracks:Vec<Track>}
impl Attribute {
    pub fn sample(&self,time:f64)->Result<Vec<f64>>{
        if !time.is_finite() || self.tracks.len()!=self.base.len(){return Err(err("invalid attribute sample"));}
        self.tracks.iter().zip(&self.base).map(|(c,b)|finite(c.sample(time).unwrap_or(*b))).collect()
    }
}
fn finite(x:f64)->Result<f64>{
    if x.is_finite(){Ok(x)}else{Err(err("nonfinite animation number"))}
}
fn number(v:&Value)->Result<f64>{
    match v {
        Value::Atom(s)=>finite(s.parse().map_err(|_|err("expected number"))?),
        _=>Err(err("invalid numeric attribute")),
    }
}
fn flatten(v:&Value,out:&mut Vec<f64>)->Result<()>{
    match v {
        Value::Tuple(a)|Value::Array(a)=>for x in a {flatten(x,out)?;},
        Value::Atom(s) if s=="true"=>out.push(1.),
        Value::Atom(s) if s=="false"=>out.push(0.),
        _=>out.push(number(v)?),
    }
    Ok(())
}
fn boolean(v:Option<&Value>)->Result<bool>{
    match v {None=>Ok(false),Some(Value::Atom(s))=>s.parse().map_err(|_|err("expected bool")),_=>Err(err("invalid bool"))}
}
fn array(v:&Value)->Result<&[Value]>{
    if let Value::Array(a)=v{Ok(a)}else{Err(err("expected array"))}
}
fn token(v:&Value)->Result<&str>{
    if let Value::String(s)=v{Ok(s)}else{Err(err("expected token"))}
}
fn infinity(v:&Value)->Result<Infinity>{
    match token(v)?{"Hold"=>Ok(Infinity::Hold),"Slope"=>Ok(Infinity::Slope),_=>Err(err("unknown infinity mode"))}
}
fn handle(v:&Value)->Result<[f64;2]>{
    match array(v)?{[x,y]=>Ok([number(x)?,number(y)?]),_=>Err(err("invalid tangent"))}
}
fn fields(v:&Value)->Result<Fields>{
    let parsed=match v {Value::String(s)|Value::Atom(s)=>text::animation_object(s)?,_=>v.clone()};
    if let Value::Map(m)=parsed{Ok(m)}else{Err(err("expected key object"))}
}
fn key(time:f64,common:&Fields,v:&Value)->Result<Key>{
    let row=fields(v)?;
    let get=|s:&str|row.get(s).or_else(||common.get(s));
    let mut k=Key::linear(time,number(row.get("value").ok_or_else(||err("missing key value"))?)?);
    k.split=boolean(get("split"))?;
    if let Some(v)=get("interpolation"){
        k.interpolation=match token(v)?{
            "Linear"=>Interpolation::Linear,"Hold"=>Interpolation::Hold,"Bezier"=>Interpolation::Bezier,
            _=>return Err(err("unknown key interpolation")),
        };
    }
    if let Some(v)=get("incoming"){k.incoming=handle(v)?;}
    if let Some(v)=get("outgoing"){k.outgoing=handle(v)?;}
    Ok(k)
}
fn typed<'a>(p:&'a Prim,name:&str,ty:&str)->Result<&'a Value>{
    p.properties.get(name).filter(|a|a.type_name==ty).map(|a|&a.value)
        .ok_or_else(||err(format!("{}: expected {ty} {name}",p.name)))
}
fn track(p:&Prim,i:usize,times:&[f64])->Result<Track>{
    let field=format!("float{i}");
    if !p.properties.contains_key(&field){return Ok(Track::default());}
    if let Some(prop)=p.properties.get(&field).filter(|a|a.type_name=="float"){number(&prop.value)?;return Ok(Track::default());}
    let rows=array(typed(p,&field,"json[]")?)?;
    if rows.len()!=times.len(){return Err(err("key count mismatch"));}
    let common=format!("{field}_common");
    let shared=if p.properties.contains_key(&common){fields(typed(p,&common,"json")?)?}else{Fields::new()};
    let over=format!("{field}_infinities");
    let modes=if p.properties.contains_key(&over){over.as_str()}else{"infinities"};
    let [pre,post]=array(typed(p,modes,"token[]")?)? else{return Err(err("expected two infinity modes"))};
    let discrete=boolean(p.properties.get(&format!("{field}_discrete")).map(|p|&p.value))?;
    let mut keys=Vec::new();
    for (&t,v) in times.iter().zip(rows){
        if !matches!(v,Value::Atom(s) if s=="null"){keys.push(key(t,&shared,v)?);}
    }
    Ok(Track{keys,pre:infinity(pre)?,post:infinity(post)?,discrete})
}
fn linked(p:&Prim,n:usize)->Result<Vec<Track>>{
    if p.kind!=format!("AnimationCurve{n}f"){return Err(err("curve dimension mismatch"));}
    let times=array(typed(p,"time","double[]")?)?.iter().map(number).collect::<Result<Vec<_>>>()?;
    if times.is_empty() || times.windows(2).any(|w|w[0]>=w[1]){return Err(err("expected strictly increasing times"));}
    let tracks=(1..=n).map(|i|track(p,i,&times)).collect::<Result<Vec<_>>>()?;
    if tracks.iter().all(|t|t.keys.is_empty()){return Err(err("empty animation curve"));}
    Ok(tracks)
}
fn inline(m:&Fields,n:usize)->Result<Vec<Track>>{
    let mut tracks=vec![Track::default();n];
    for (s,v) in m{
        let time=finite(s.parse().map_err(|_|err("invalid sample time"))?)?;
        let mut values=Vec::new();
        flatten(v,&mut values)?;
        if values.len()!=n{return Err(err("sample size mismatch"));}
        for (t,x) in tracks.iter_mut().zip(values){t.keys.push(Key::linear(time,x));}
    }
    for t in &mut tracks {
        t.keys.sort_by(|a,b|a.time.total_cmp(&b.time));
        if t.keys.windows(2).any(|w|w[0].time==w[1].time){return Err(err("duplicate sample time"));}
    }
    Ok(tracks)
}
impl Document{
    pub fn attribute_animation(&self,owner:&Prim,name:&str)->Result<Attribute>{
        let prop=owner.properties.get(name).ok_or_else(||err(format!("missing base {name}")))?;
        let mut base=Vec::new();
        flatten(&prop.value,&mut base)?;
        let samples=owner.properties.get(&format!("{name}.timesamples"));
        let tracks=match samples{
            None=>vec![Track::default();base.len()],
            Some(s) if s.type_name!=prop.type_name=>return Err(err("sample type mismatch")),
            Some(Property{value:Value::Map(m),..})=>inline(m,base.len())?,
            Some(Property{value:Value::Path(path),..})=>{
                let curve=self.find(path).ok_or_else(||err(format!("missing curve {path}")))?;
                let tracks=linked(curve,base.len())?;
                for (i,b) in base.iter_mut().enumerate(){if let Some(p)=curve.properties.get(&format!("float{}",i+1)).filter(|p|p.type_name=="float"){*b=number(&p.value)?;}}
                tracks
            },
            _=>return Err(err("expected sample map or curve path")),
        };
        Ok(Attribute{base,tracks})
    }
    pub fn sample_attribute(&self,owner:&Prim,name:&str,time:f64)->Result<Vec<f64>>{
        self.attribute_animation(owner,name)?.sample(time)
    }
}
impl Track {
    /// Keys must be sorted by time. An empty component uses the attribute base.
    pub fn sample(&self,t:f64)->Option<f64>{
        let i=self.keys.partition_point(|k|k.time<=t);
        let left=self.keys.get(..i)?.last();
        let right=self.keys.get(i..)?.first();
        let (a,b)=match (left,right){
            (Some(a),Some(b))=>(a,b),
            (None,Some(b))=>(b,self.keys.get(1).unwrap_or(b)),
            (Some(a),None)=>(self.keys.get(i.saturating_sub(2)).unwrap_or(a),a),
            _=>return None,
        };
        Some(sample_pair(*a,*b,t,self.discrete,self.pre,self.post))
    }
}
/// Evaluate the bracketing pair or the first/last pair outside the key range.
pub fn sample_pair(a:Key,b:Key,t:f64,discrete:bool,pre:Infinity,post:Infinity)->f64{
    let dt=b.time-a.time;
    if dt<=0. || t==a.time{return a.value;}
    if t==b.time{return b.value;}
    let interp=if discrete{Interpolation::Hold}else{a.interpolation};
    let linear=(b.value-a.value)/dt;
    if t<a.time || t>b.time{
        let (k,h,mode)=if t<a.time{(a,a.outgoing,pre)}else{(b,b.incoming,post)};
        let slope=match (mode,interp){
            (Infinity::Slope,Interpolation::Linear)=>linear,
            (Infinity::Slope,Interpolation::Bezier) if h[0].abs()>1e-6=>h[1]/h[0],
            _=>0.,
        };
        return k.value+(t-k.time)*slope;
    }
    match interp{
        Interpolation::Hold=>a.value,
        Interpolation::Linear=>a.value+(t-a.time)*linear,
        Interpolation::Bezier=>{
            let u=solve_monotonic(t-a.time,[0.,a.outgoing[0].clamp(0.,dt),(dt+b.incoming[0]).clamp(0.,dt),dt]);
            bez(u,[a.value,a.value+a.outgoing[1],b.value+b.incoming[1],b.value])
        }
    }
}
fn bez(t: f64, p: [f64; 4]) -> f64 {
    let mt = 1.0 - t;
    mt * mt * mt * p[0] + 3.0 * mt * mt * t * p[1] + 3.0 * mt * t * t * p[2] + t * t * t * p[3]
}

fn dbez(t: f64, p: [f64; 4]) -> f64 {
    let mt = 1.0 - t;
    3.0 * mt * mt * (p[1] - p[0]) + 6.0 * mt * t * (p[2] - p[1]) + 3.0 * t * t * (p[3] - p[2])
}

/// The parameter where the Bézier `p` (non-decreasing: its inner points lie between its ends)
/// reaches `x`: Newton steps kept inside a shrinking bracket, halving when a step leaves it.
fn solve_monotonic(x: f64, p: [f64; 4]) -> f64 {
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    let span = p[3] - p[0];
    let mut s = if span > 1e-12 { ((x - p[0]) / span).clamp(0.0, 1.0) } else { 0.5 };
    for _ in 0..48 {
        let err = bez(s, p) - x;
        if err.abs() < 1e-10 {
            break;
        }
        if err < 0.0 {
            lo = s;
        } else {
            hi = s;
        }
        let d = dbez(s, p);
        let next = if d.abs() > 1e-12 { s - err / d } else { f64::NAN };
        s = if next > lo && next < hi { next } else { 0.5 * (lo + hi) };
    }
    s
}
fn put(p:&mut Prim,n:&str,ty:&str,value:Value){
    p.properties.insert(n.into(),Property{type_name:ty.into(),value});
}
fn atom(x:f64)->Value{Value::Atom(x.to_string())}
fn modes(c:&Track)->Value{
    Value::Array([c.pre,c.post].into_iter().map(|m|Value::String(format!("{m:?}"))).collect())
}
fn key_fields(k:&Key)->Result<Fields>{
    for x in [k.value,k.time,k.incoming[0],k.incoming[1],k.outgoing[0],k.outgoing[1]]{finite(x)?;}
    Ok(Fields::from([
        ("split".into(),Value::Atom(k.split.to_string())),
        ("interpolation".into(),Value::String(format!("{:?}",k.interpolation))),
        ("incoming".into(),Value::Array(k.incoming.map(atom).to_vec())),
        ("outgoing".into(),Value::Array(k.outgoing.map(atom).to_vec())),
    ]))
}
fn encode_track(p:&mut Prim,i:usize,t:&Track,first:&Track,times:&[f64])->Result<()>{
    let Some(start)=t.keys.first() else{return Ok(())};
    if t.keys.windows(2).any(|w|w[0].time>=w[1].time){return Err(err("keys must be strictly ordered"));}
    let name=format!("float{i}");
    if modes(t)!=modes(first){put(p,&format!("{name}_infinities"),"token[]",modes(t));}
    if t.discrete{put(p,&format!("{name}_discrete"),"bool",Value::Atom("true".into()));}
    let mut common=key_fields(start)?;
    for k in &t.keys{
        let row=key_fields(k)?;
        common.retain(|s,v|row.get(s)==Some(&*v));
    }
    let mut rows=Vec::new();
    let mut keys=t.keys.iter().peekable();
    for &time in times{
        if let Some(k)=keys.next_if(|k|k.time==time){
            let mut row=key_fields(k)?;
            row.retain(|s,_|!common.contains_key(s));
            row.insert("value".into(),atom(k.value));
            rows.push(Value::Map(row));
        }else{rows.push(Value::Atom("null".into()));}
    }
    if !common.is_empty(){put(p,&format!("{name}_common"),"json",Value::String(text::json_value(&Value::Map(common))));}
    put(p,&name,"json[]",Value::Array(rows));
    Ok(())
}
pub fn curve_prim(name:&str,tracks:&[Track])->Result<Prim>{
    if !crate::is_identifier(name){return Err(err("invalid animation name"));}
    let first=tracks.iter().find(|t|!t.keys.is_empty()).ok_or_else(||err("empty animation curve"))?;
    let mut p=Prim{specifier:"def".into(),kind:format!("AnimationCurve{}f",tracks.len()),name:name.into(),..Prim::default()};
    let mut times:Vec<_>=tracks.iter().flat_map(|c|c.keys.iter().map(|k|k.time)).collect();
    times.sort_by(f64::total_cmp);
    times.dedup();
    put(&mut p,"time","double[]",Value::Array(times.iter().copied().map(atom).collect()));
    put(&mut p,"infinities","token[]",modes(first));
    for (i,t) in tracks.iter().enumerate(){encode_track(&mut p,i+1,t,first,&times)?;}
    Ok(p)
}
pub fn bind_curve(owner:&mut Prim,name:&str,path:&str)->Result<()>{
    if !path.starts_with('/') || !path[1..].split('/').all(crate::is_identifier){return Err(err("invalid animation path"));}
    let ty=owner.properties.get(name).ok_or_else(||err("missing animation base"))?.type_name.clone();
    put(owner,&format!("{name}.timesamples"),&ty,Value::Path(path.into()));
    Ok(())
}

/// Encode unkeyed components as explicit constants without creating keys.
pub fn curve_prim_with_base(name:&str,tracks:&[Track],base:&[f64])->Result<Prim>{
    if tracks.len()!=base.len(){return Err(err("base dimension mismatch"));}
    let mut p=curve_prim(name,tracks)?;
    for (i,(track,value)) in tracks.iter().zip(base).enumerate(){if track.keys.is_empty(){put(&mut p,&format!("float{}",i+1),"float",atom(finite(*value)?));}}
    Ok(p)
}
