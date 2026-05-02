// Simple ENV wrapper for my Rust -> Lua interpreter

use crate::ast::*;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Env {
    vars: HashMap<String, Value>,
}

impl Env {
    pub fn new() -> Self {
        Self {
            vars: HashMap::new(),
        }
    }

    pub fn get(&self, var_name: &str) -> Value {
        self.vars.get(var_name).cloned().unwrap_or(Value::Nil)
    }

    pub fn set(&mut self, var_name: &str, val: Value) {
        self.vars.insert(var_name.to_string(), val);
    }
}
