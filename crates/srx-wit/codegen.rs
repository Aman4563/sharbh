//! Pure-Rust generator for the `sharbh:core` host bindings in `src/bindings.rs`.
//!
//! `build.rs` and `tests/bindings.rs` share this file. It is not part of the library.
//! It fails on each WIT construct that it cannot express, so no contract change is silent.

use std::fmt::Write as _;
use wit_parser::{
    Function, Handle, Interface, PackageId, Resolve, Type, TypeDefKind, TypeId, World, WorldItem,
};

const HEADER: &str = "\
// @generated from `wit/*.wit` by `codegen.rs`. Do not edit.
// Regenerate: `SRX_WIT_BLESS=1 cargo build -p srx-wit`.
";

const KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "do", "dyn",
    "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
    "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
    "static", "struct", "trait", "true", "try", "type", "typeof", "unsafe", "unsized", "use",
    "virtual", "where", "while", "yield",
];

/// Renders the bindings for `sources`, given as `(file name, WIT text)` pairs.
///
/// Each file is one package. The package major version names its module (`v1`, `v2`).
pub fn generate(sources: &[(&str, &str)]) -> Result<String, String> {
    let mut packages = Vec::with_capacity(sources.len());
    for (path, text) in sources {
        let mut resolve = Resolve::default();
        let id = resolve
            .push_source(path, text)
            .map_err(|error| format!("{path}: {error:#}"))?;
        let version = resolve.packages[id].name.version.as_ref();
        let major = version
            .map(|version| version.major)
            .ok_or_else(|| format!("{path}: the package has no version"))?;
        packages.push((major, resolve, id));
    }
    packages.sort_by_key(|(major, _, _)| *major);
    if packages.windows(2).any(|pair| pair[0].0 == pair[1].0) {
        return Err("two WIT packages share one major version".to_owned());
    }

    let mut out = HEADER.to_owned();
    for (major, resolve, id) in &packages {
        package(&mut out, *major, resolve, *id)?;
    }
    Ok(out)
}

fn package(out: &mut String, major: u64, resolve: &Resolve, id: PackageId) -> Result<(), String> {
    let package = &resolve.packages[id];
    let name = &package.name;
    line(out, 0, "");
    line(out, 0, &format!("/// Bindings for `{name}`."));
    line(out, 0, &format!("pub mod v{major} {{"));
    line(out, 1, &format!("pub const PACKAGE: &str = \"{name}\";"));
    for (interface_name, interface_id) in &package.interfaces {
        let wit_id = resolve.id_of_name(id, interface_name);
        interface(
            out,
            resolve,
            &resolve.interfaces[*interface_id],
            interface_name,
            &wit_id,
        )?;
    }
    line(out, 0, "");
    line(out, 1, "pub mod worlds {");
    for (world_name, world_id) in &package.worlds {
        let wit_id = resolve.id_of_name(id, world_name);
        world(
            out,
            resolve,
            &resolve.worlds[*world_id],
            world_name,
            &wit_id,
        )?;
    }
    line(out, 1, "}");
    line(out, 0, "}");
    Ok(())
}

fn interface(
    out: &mut String,
    resolve: &Resolve,
    interface: &Interface,
    name: &str,
    wit_id: &str,
) -> Result<(), String> {
    line(out, 0, "");
    line(out, 1, &format!("/// `{wit_id}`"));
    line(out, 1, &format!("pub mod {} {{", ident(name)?));
    line(
        out,
        2,
        &format!("pub const INTERFACE_ID: &str = \"{wit_id}\";"),
    );
    for function in interface.functions.values() {
        let constant = member_name(resolve, function)?.to_uppercase();
        let value = function.item_name();
        line(
            out,
            2,
            &format!("pub const {constant}: &str = \"{value}\";"),
        );
    }

    let mut resources = Vec::new();
    for (type_name, type_id) in &interface.types {
        match &resolve.types[*type_id].kind {
            TypeDefKind::Record(record) => {
                line(out, 0, "");
                line(out, 2, "#[derive(Debug, Clone, PartialEq)]");
                line(out, 2, &format!("pub struct {} {{", pascal(type_name)));
                for field in &record.fields {
                    let ty = rust_type(resolve, &field.ty)?;
                    line(out, 3, &format!("pub {}: {ty},", ident(&field.name)?));
                }
                line(out, 2, "}");
            }
            TypeDefKind::Enum(cases) => {
                line(out, 0, "");
                line(out, 2, "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]");
                line(out, 2, &format!("pub enum {} {{", pascal(type_name)));
                for case in &cases.cases {
                    line(out, 3, &format!("{},", pascal(&case.name)));
                }
                line(out, 2, "}");
            }
            TypeDefKind::Resource => resources.push(pascal(type_name)),
            other => {
                return Err(format!(
                    "{wit_id}: unsupported type '{type_name}' ({})",
                    other.as_str()
                ));
            }
        }
    }

    line(out, 0, "");
    line(out, 2, "/// Host implementation of this interface.");
    line(out, 2, "pub trait Host {");
    for resource in resources {
        line(
            out,
            3,
            &format!("/// Host state behind one `{resource}` handle."),
        );
        line(out, 3, &format!("type {resource};"));
    }
    for function in interface.functions.values() {
        let signature = signature(resolve, function)?;
        line(out, 3, &format!("{signature};"));
    }
    line(out, 2, "}");
    line(out, 1, "}");
    Ok(())
}

fn world(
    out: &mut String,
    resolve: &Resolve,
    world: &World,
    name: &str,
    wit_id: &str,
) -> Result<(), String> {
    line(out, 2, &format!("/// `{wit_id}`"));
    line(out, 2, &format!("pub mod {} {{", ident(name)?));
    line(out, 3, &format!("pub const WORLD_ID: &str = \"{wit_id}\";"));

    let mut imports = Vec::new();
    for item in world.imports.values() {
        let WorldItem::Interface { id, .. } = item else {
            return Err(format!("{wit_id}: only interface imports are supported"));
        };
        imports.push(interface_id(resolve, *id)?);
    }
    let mut exports = Vec::new();
    let mut functions = Vec::new();
    for item in world.exports.values() {
        match item {
            WorldItem::Interface { id, .. } => exports.push(interface_id(resolve, *id)?),
            WorldItem::Function(function) => {
                exports.push(function.name.clone());
                functions.push(signature(resolve, function)?);
            }
            WorldItem::Type { .. } => {
                return Err(format!("{wit_id}: type exports are not supported"));
            }
        }
    }
    for (constant, ids) in [("IMPORTS", imports), ("EXPORTS", exports)] {
        line(out, 3, &format!("pub const {constant}: &[&str] = &["));
        for id in ids {
            line(out, 4, &format!("\"{id}\","));
        }
        line(out, 3, "];");
    }
    if !functions.is_empty() {
        line(out, 3, "/// Functions that a guest of this world exports.");
        line(out, 3, "pub trait Guest {");
        for signature in functions {
            line(out, 4, &format!("{signature};"));
        }
        line(out, 3, "}");
    }
    line(out, 2, "}");
    Ok(())
}

fn interface_id(resolve: &Resolve, id: wit_parser::InterfaceId) -> Result<String, String> {
    resolve
        .id_of(id)
        .ok_or_else(|| "anonymous interfaces are not supported".to_owned())
}

/// Returns the `snake_case` member name. Resource methods carry the resource name first.
fn member_name(resolve: &Resolve, function: &Function) -> Result<String, String> {
    let name = snake(function.item_name());
    match function.kind.resource() {
        Some(id) => Ok(format!("{}_{name}", snake(type_name(resolve, id)?))),
        None => Ok(name),
    }
}

fn signature(resolve: &Resolve, function: &Function) -> Result<String, String> {
    if function.kind.is_async() {
        return Err(format!(
            "async function '{}' is not supported",
            function.name
        ));
    }
    let mut params = vec!["&mut self".to_owned()];
    for param in &function.params {
        let name = if param.name == "self" {
            "handle".to_owned()
        } else {
            ident(&param.name)?
        };
        params.push(format!("{name}: {}", rust_type(resolve, &param.ty)?));
    }
    let name = member_name(resolve, function)?;
    let params = params.join(", ");
    match &function.result {
        Some(ty) => Ok(format!(
            "fn {name}({params}) -> {}",
            rust_type(resolve, ty)?
        )),
        None => Ok(format!("fn {name}({params})")),
    }
}

fn type_name(resolve: &Resolve, id: TypeId) -> Result<&str, String> {
    resolve.types[id]
        .name
        .as_deref()
        .ok_or_else(|| "anonymous resources are not supported".to_owned())
}

fn rust_type(resolve: &Resolve, ty: &Type) -> Result<String, String> {
    let primitive = match ty {
        Type::Bool => "bool",
        Type::U8 => "u8",
        Type::U16 => "u16",
        Type::U32 => "u32",
        Type::U64 => "u64",
        Type::S8 => "i8",
        Type::S16 => "i16",
        Type::S32 => "i32",
        Type::S64 => "i64",
        Type::F32 => "f32",
        Type::F64 => "f64",
        Type::Char => "char",
        Type::String => "String",
        Type::ErrorContext => return Err("error-context is not supported".to_owned()),
        Type::Id(id) => return defined_type(resolve, *id),
    };
    Ok(primitive.to_owned())
}

fn defined_type(resolve: &Resolve, id: TypeId) -> Result<String, String> {
    let definition = &resolve.types[id];
    let optional = |ty: &Option<Type>| match ty {
        Some(ty) => rust_type(resolve, ty),
        None => Ok("()".to_owned()),
    };
    match &definition.kind {
        TypeDefKind::Record(_) | TypeDefKind::Enum(_) => Ok(pascal(type_name(resolve, id)?)),
        TypeDefKind::List(item) => Ok(format!("Vec<{}>", rust_type(resolve, item)?)),
        TypeDefKind::Option(item) => Ok(format!("Option<{}>", rust_type(resolve, item)?)),
        TypeDefKind::Result(result) => Ok(format!(
            "Result<{}, {}>",
            optional(&result.ok)?,
            optional(&result.err)?
        )),
        TypeDefKind::Tuple(tuple) => {
            let mut items = String::new();
            for item in &tuple.types {
                items.push_str(&rust_type(resolve, item)?);
                items.push(',');
            }
            Ok(format!("({items})"))
        }
        TypeDefKind::Handle(Handle::Own(resource)) => {
            Ok(format!("Self::{}", pascal(type_name(resolve, *resource)?)))
        }
        TypeDefKind::Handle(Handle::Borrow(resource)) => {
            Ok(format!("&Self::{}", pascal(type_name(resolve, *resource)?)))
        }
        other => Err(format!("unsupported type ({})", other.as_str())),
    }
}

fn line(out: &mut String, depth: usize, text: &str) {
    if !text.is_empty() {
        // Writing to a `String` cannot fail.
        let _ = write!(out, "{:width$}{text}", "", width = depth * 4);
    }
    out.push('\n');
}

fn snake(kebab: &str) -> String {
    kebab.replace('-', "_").to_lowercase()
}

fn ident(kebab: &str) -> Result<String, String> {
    let name = snake(kebab);
    if matches!(name.as_str(), "crate" | "self" | "super") {
        return Err(format!("'{kebab}' is a reserved Rust name"));
    }
    if KEYWORDS.contains(&name.as_str()) {
        return Ok(format!("r#{name}"));
    }
    Ok(name)
}

fn pascal(kebab: &str) -> String {
    kebab
        .split('-')
        .flat_map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .into_iter()
                .flat_map(char::to_uppercase)
                .chain(chars.flat_map(char::to_lowercase))
        })
        .collect()
}
