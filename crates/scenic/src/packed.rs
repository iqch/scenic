//! Typed numeric arrays encoded using the existing Scenic blob representation.
use crate::{Blob, Value, Result, err};

fn layout(ty: &str) -> Option<(&'static str, usize, usize)> {
    let base = ty.strip_suffix("[]")?;
    let (kind, width, lanes) = match base {
        "float" => ("f32le", 4, 1), "float2" => ("f32le", 4, 2), "float3" => ("f32le", 4, 3), "float4" => ("f32le", 4, 4),
        "double" => ("f64le", 8, 1), "double2" => ("f64le", 8, 2), "double3" => ("f64le", 8, 3), "double4" => ("f64le", 8, 4),
        "int" => ("i32le", 4, 1), "uint" => ("u32le", 4, 1), "int64" => ("i64le", 8, 1), "uint64" => ("u64le", 8, 1),
        "color3c" => ("u8", 1, 3), "color4c" => ("u8", 1, 4),
        _ => return None,
    }; Some((kind, width, lanes))
}

pub(crate) fn pack(ty: &str, value: &Value) -> Option<Value> {
    let (kind, _, lanes) = layout(ty)?;
    let Value::Array(items) = value else { return None; };
    if items.is_empty() { return None; }
    let mut bytes = Vec::new();
    for item in items {
        let parts = if lanes == 1 { std::slice::from_ref(item) } else if let Value::Tuple(parts) = item { parts.as_slice() } else { return None; };
        if parts.len() != lanes { return None; }
        for part in parts {
            let Value::Atom(s) = part else { return None; };
            match kind {
                "f32le" => { let x = s.parse::<f32>().ok()?; if !x.is_finite() { return None; } bytes.extend(x.to_le_bytes()); },
                "f64le" => { let x = s.parse::<f64>().ok()?; if !x.is_finite() { return None; } bytes.extend(x.to_le_bytes()); },
                "i32le" => bytes.extend(s.parse::<i32>().ok()?.to_le_bytes()),
                "u32le" => bytes.extend(s.parse::<u32>().ok()?.to_le_bytes()),
                "i64le" => bytes.extend(s.parse::<i64>().ok()?.to_le_bytes()),
                "u64le" => bytes.extend(s.parse::<u64>().ok()?.to_le_bytes()),
                "u8" => bytes.push(s.parse::<u8>().ok()?),
                _ => return None,
            }
        }
    }
    Some(Blob { layout: kind.into(), count: items.len(), bytes }.to_value())
}

pub(crate) fn unpack(ty: &str, value: Value) -> Result<Value> {
    let Some((kind, width, lanes)) = layout(ty) else { return Ok(value); };
    if !matches!(&value, Value::Call(name, _) if name == "blob") { return Ok(value); }
    let blob = Blob::from_value(&value)?;
    if blob.layout != kind || blob.count.checked_mul(width * lanes) != Some(blob.bytes.len()) { return Err(err("invalid typed array blob layout or size")); }
    let mut items = Vec::with_capacity(blob.count);
    for item in blob.bytes.chunks_exact(width * lanes) {
        let mut parts = Vec::with_capacity(lanes);
        for c in item.chunks_exact(width) {
            let s = match kind {
                "f32le" => { let x = f32::from_le_bytes(c.try_into().map_err(|_| err("invalid float"))?); if !x.is_finite() { return Err(err("nonfinite float")); } x.to_string() },
                "f64le" => { let x = f64::from_le_bytes(c.try_into().map_err(|_| err("invalid double"))?); if !x.is_finite() { return Err(err("nonfinite double")); } x.to_string() },
                "i32le" => i32::from_le_bytes(c.try_into().map_err(|_| err("invalid int"))?).to_string(),
                "u32le" => u32::from_le_bytes(c.try_into().map_err(|_| err("invalid uint"))?).to_string(),
                "i64le" => i64::from_le_bytes(c.try_into().map_err(|_| err("invalid int64"))?).to_string(),
                "u64le" => u64::from_le_bytes(c.try_into().map_err(|_| err("invalid uint64"))?).to_string(),
                "u8" => c[0].to_string(),
                _ => return Err(err("unsupported typed array")),
            };
            parts.push(Value::Atom(s));
        }
        items.push(if lanes == 1 { parts.remove(0) } else { Value::Tuple(parts) });
    }
    Ok(Value::Array(items))
}
