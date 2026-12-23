use std::time::Duration;

use crate::monkey::script::{DynScript, DynScriptCfg};

inventory::collect!(ScriptFactory);

#[derive(Clone, PartialEq)]
pub struct ScriptParametersSchema {
    key: &'static str,
    meta: ScriptMeta,
    defined: Vec<Parameter>,
}

impl ScriptParametersSchema {
    pub fn iter(&self) -> impl Iterator<Item = Parameter> {
        self.defined.clone().into_iter()
    }

    pub fn label(&self) -> String {
        self.meta.label.to_owned()
    }
}

pub struct ScriptFactory {
    key: &'static str,
    meta: fn() -> ScriptMeta,
    parameters: fn() -> Vec<Parameter>,
    create: fn(serde_json::Value) -> anyhow::Result<DynScriptCfg>,
}

impl ScriptFactory {
    pub const fn new(
        key: &'static str,
        parameters: fn() -> Vec<Parameter>,
        create: fn(serde_json::Value) -> anyhow::Result<DynScriptCfg>,
    ) -> Self {
        Self::new_meta(key, ScriptMeta::default, parameters, create)
    }

    pub const fn new_meta(
        key: &'static str,
        meta: fn() -> ScriptMeta,
        parameters: fn() -> Vec<Parameter>,
        create: fn(serde_json::Value) -> anyhow::Result<DynScriptCfg>,
    ) -> Self {
        Self {
            key,
            meta,
            parameters,
            create,
        }
    }

    pub fn has_key(&self, key: &str) -> bool {
        self.key == key
    }

    pub fn create(&self) -> ScriptParametersSchema {
        ScriptParametersSchema {
            key: self.key,
            meta: (self.meta)(),
            defined: (self.parameters)(),
        }
    }

    pub fn create_from_data(&self, data: serde_json::Value) -> anyhow::Result<DynScriptCfg> {
        (self.create)(data)
    }

    pub fn key(&self) -> String {
        self.key.to_owned()
    }

    pub fn label(&self) -> String {
        (self.meta)().label
    }

    pub fn description(&self) -> String {
        (self.meta)().description
    }
}

#[derive(Clone, Default, PartialEq)]
pub struct ScriptMeta {
    pub label: String,
    pub description: String,
}

impl ScriptMeta {
    pub fn new(label: impl ToString, description: impl ToString) -> Self {
        Self {
            label: label.to_string(),
            description: description.to_string(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub label: String,
    pub unit: String,
    pub schema: ParameterSchema,
}

impl Parameter {
    pub fn new(name: impl ToString, label: impl ToString, schema: ParameterSchema) -> Self {
        Self::new_unit(name, label, "", schema)
    }

    pub fn new_unit(
        name: impl ToString,
        label: impl ToString,
        unit: impl ToString,
        schema: ParameterSchema,
    ) -> Self {
        Self {
            name: name.to_string(),
            label: label.to_string(),
            unit: unit.to_string(),
            schema,
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum ParameterSchema {
    Float(FloatSchema),
    Duration(DurationSchema),
}

impl ParameterSchema {
    pub fn float(from: f64, to: f64) -> Self {
        Self::Float(FloatSchema { from, to })
    }

    pub fn duration(from: Duration, to: Duration) -> Self {
        Self::Duration(DurationSchema { from, to })
    }
}

#[derive(Clone, Default, PartialEq)]
pub struct FloatSchema {
    pub from: f64,
    pub to: f64,
}

#[derive(Clone, Default, PartialEq)]
pub struct DurationSchema {
    pub from: Duration,
    pub to: Duration,
}
