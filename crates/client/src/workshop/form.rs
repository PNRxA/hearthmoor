//! Scenario files as Godot dictionaries, and back.

use godot::prelude::*;
use hm_words::say;
use toml::{Table, Value};

/// Deeper than any scenario goes.
const DEPTH: usize = 12;

pub fn to_dict(t: &Table) -> VarDictionary {
    let mut d = VarDictionary::new();
    for (k, v) in t {
        d.set(k.as_str(), &to_variant(v));
    }
    d
}

fn to_variant(v: &Value) -> Variant {
    match v {
        Value::String(s) => GString::from(s).to_variant(),
        Value::Integer(n) => n.to_variant(),
        Value::Float(n) => n.to_variant(),
        Value::Boolean(b) => b.to_variant(),
        Value::Datetime(t) => GString::from(&t.to_string()).to_variant(),
        Value::Array(a) => a.iter().map(to_variant).collect::<VarArray>().to_variant(),
        Value::Table(t) => to_dict(t).to_variant(),
    }
}

pub fn to_table(d: &VarDictionary) -> Result<Table, String> {
    table(d, DEPTH)
}

fn table(d: &VarDictionary, left: usize) -> Result<Table, String> {
    let left = left.checked_sub(1).ok_or_else(|| say!("This goes too deep."))?;
    let mut t = Table::new();
    for (k, v) in d.iter_shared() {
        if !v.is_nil() {
            t.insert(k.to_string(), value(&v, left)?);
        }
    }
    Ok(t)
}

fn value(v: &Variant, left: usize) -> Result<Value, String> {
    let odd = || say!("\"{value}\" cannot be written down.", value = v.to_string());
    Ok(match v.get_type() {
        VariantType::BOOL => Value::Boolean(v.to()),
        VariantType::INT => Value::Integer(v.to()),
        VariantType::FLOAT => {
            let n: f64 = v.to();
            // Sliders and arithmetic make 3.0 out of 3.
            if n.fract() == 0.0 && n.abs() < 1e15 {
                Value::Integer(n as i64)
            } else {
                Value::Float(n)
            }
        }
        VariantType::STRING | VariantType::STRING_NAME => Value::String(v.to_string()),
        VariantType::DICTIONARY => Value::Table(table(&v.try_to().map_err(|_| odd())?, left)?),
        VariantType::ARRAY => {
            let left = left.checked_sub(1).ok_or_else(|| say!("This goes too deep."))?;
            let a: AnyArray = v.try_to().map_err(|_| odd())?;
            Value::Array(a.iter_shared().map(|v| value(&v, left)).collect::<Result<_, _>>()?)
        }
        _ => return Err(odd()),
    })
}
