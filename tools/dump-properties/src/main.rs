use std::{
    collections::{HashMap, HashSet},
    ffi::CString,
    io::Read,
};

use anyhow::Result;
use mpv::node::Node;
use serde::Deserialize;
use tree_sitter::StreamingIterator;

fn main() -> Result<()> {
    let mpv = mpv::handle::Builder::new()?.build()?;
    let property_list: Vec<String> = mpv.get_property(c"property-list")?;

    let mut duplicates = HashSet::new();

    let options = mpv
        .get_property::<Vec<String>>(c"options")?
        .into_iter()
        .filter_map(|n| {
            // Skip commandline-only options
            if !property_list.contains(&n) {
                return None;
            }

            // Playlist's option type does not match what it reports
            if n == "playlist" {
                return None;
            }

            let info: OptionInfo = mpv
                .get_property(&CString::new(format!("option-info/{n}")).unwrap())
                .unwrap();

            if n == info.name {
                Some(info)
            } else {
                duplicates.insert(info.name);
                None
            }
        })
        .map(|info| {
            let name = info.name.clone();

            let r#type = match (info.r#type.as_str(), &info.default_value, &info.choices) {
                ("Flag", None | Some(Node::Flag(_)), None) => PropertyType::Type("bool"),

                ("Double", None | Some(Node::Double(_)), None) => PropertyType::Type("f64"),

                ("Float", None | Some(Node::Double(_)), None) => PropertyType::Type("f32"),

                ("Aspect", None | Some(Node::Double(_)), None) => PropertyType::Type("f64"),

                ("Double", Some(Node::String(default)), None) if default == c"default" => {
                    PropertyType::Type("DefaultOr<f64>")
                }

                ("Float", Some(Node::String(default)), None) if default == c"default" => {
                    PropertyType::Type("DefaultOr<f32>")
                }

                ("Integer" | "Integer64", None | Some(Node::Int64(_)), None) => {
                    PropertyType::Type("i64")
                }

                ("ByteSize", None | Some(Node::Int64(_)), None) => PropertyType::Type("i64"),

                ("String", None | Some(Node::String(_)), None) => PropertyType::Type("CString"),

                ("Color", None | Some(Node::String(_)), None) => PropertyType::Type("Color"),

                ("String list", None | Some(Node::Array(_)), None) => {
                    PropertyType::Type("Vec<CString>")
                }

                ("Choice", _, Some(choices)) => {
                    let choices = choices
                        .iter()
                        .filter_map(|c| {
                            let forced_rust_name = match (info.name.as_str(), c.as_str()) {
                                // Filter out aliases
                                ("play-direction" | "play-dir", "+" | "-")
                                | ("playlist-start", "no")
                                | ("loop-playlist", "yes")
                                | ("loop-file", "yes")
                                | ("hr-seek", "always")
                                | ("screenshot-format" | "vo-image-format", "jpeg") => return None,

                                ("osd-level", "0" | "1" | "2" | "3") => Some(format!("Level{c}")),
                                ("curl-http-version", "1.0") => Some("V1_0".to_string()),
                                ("curl-http-version", "1.1") => Some("V1_1".to_string()),
                                ("curl-http-version", "2") => Some("V2".to_string()),
                                ("curl-http-version", "2tls") => Some("V2Tls".to_string()),
                                ("curl-http-version", "2-prior-knowledge") => {
                                    Some("V2PriorKnowledge".to_string())
                                }
                                ("curl-http-version", "3") => Some("V3".to_string()),
                                ("curl-http-version", "3only") => Some("V3Only".to_string()),

                                _ => None,
                            };

                            Some(EnumChoice {
                                name: c.to_owned(),
                                forced_rust_name,
                            })
                        })
                        .collect::<Vec<_>>();

                    let value_choice = if info.min.is_some() || info.max.is_some() {
                        Some(match info.name.as_str() {
                            "hwdec-software-fallback" => "AfterFrames",
                            "video-backward-overlap" | "audio-backward-overlap" => "Keyframes",
                            "frames" | "hwdec-extra-frames" => "Frames",
                            "pipewire-buffer" | "pulse-buffer" => "Ms",
                            "cursor-autohide" => "AfterMs",
                            "ontop-level" => "Level",
                            "screen"
                            | "fs-screen"
                            | "drm-draw-plane"
                            | "drm-drmprime-video-plane"
                            | "edition"
                            | "playlist-start" => "Index",
                            "target-peak"
                            | "hdr-reference-white"
                            | "sub-hdr-peak"
                            | "image-subs-hdr-peak" => "Nits",
                            "dither-depth" => "Bits",
                            "target-contrast" | "icc-force-contrast" => "Ratio",
                            "zimg-threads" => "Threads",
                            "ab-loop-count" | "loop-playlist" | "loop-file" => "Times",
                            "aid" | "vid" | "sid" | "secondary-sid" => "Id",
                            "hls-bitrate" => "Bitrate",
                            "autosync" => "Factor",
                            "dvd-region" => "Code",
                            "video-rotate" => "Degrees",
                            "cuda-decode-device" => "Device",
                            _ => panic!("unexpected value choice for option {}", info.name),
                        })
                    } else {
                        None
                    };

                    PropertyType::Enum {
                        choices,
                        value_choice,
                    }
                }
                _ => PropertyType::Unknown(Some(info)),
            };

            PropertySpec {
                name,
                source: PropertySource::Option,
                r#type,
            }
        })
        .collect::<Vec<_>>();

    let option_names = options
        .iter()
        .map(|o| o.name.as_str())
        .collect::<HashSet<_>>();

    let source = {
        let player_command_c_filename = std::env::args()
            .nth(1)
            .ok_or(anyhow::anyhow!("mpv player/command.c filename not passed"))?;

        let mut buf = String::new();
        std::fs::File::open(&player_command_c_filename)?.read_to_string(&mut buf)?;

        buf
    };

    let language: tree_sitter::Language = tree_sitter_c::LANGUAGE.into();

    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&language)?;

    let tree = parser
        .parse(&source, None)
        .ok_or(anyhow::anyhow!("failed to parse player/command.c"))?;

    let functions_query = {
        let query = "
        (function_definition
          declarator: (function_declarator
                        declarator: (identifier) @name)
          body: (_) @body)
        ";

        tree_sitter::Query::new(&language, query)?
    };

    let fn_name_capture = functions_query.capture_index_for_name("name").unwrap();
    let fn_body_capture = functions_query.capture_index_for_name("body").unwrap();

    let mut functions = tree_sitter::QueryCursor::new();

    let properties = {
        let q = tree_sitter::Query::new(
            &language,
            "
            (init_declarator
              declarator: (array_declarator
                            declarator: (identifier) @name
                            (#eq? @name \"mp_properties_base\"))
              value: (_) @initializer)
            ",
        )?;

        let initializer = q.capture_index_for_name("initializer").unwrap();

        tree_sitter::QueryCursor::new()
            .captures(&q, tree.root_node(), source.as_bytes())
            .filter_map(|(m, i)| {
                let c = m.captures()[*i];

                (c.index == initializer).then_some(c.node)
            })
            .next()
            .copied()
            .ok_or(anyhow::anyhow!(
                "failed to find mp_properties_base initializer node"
            ))?
    };

    let mut function_bodies = HashMap::new();

    let mut matches = functions.matches(&functions_query, tree.root_node(), source.as_bytes());

    while let Some(m) = matches.next() {
        let name = m
            .nodes_for_capture_index(fn_name_capture)
            .next()
            .unwrap()
            .utf8_text(source.as_bytes())
            .unwrap()
            .to_owned();

        let body = m
            .nodes_for_capture_index(fn_body_capture)
            .next()
            .unwrap()
            .to_owned();

        function_bodies.insert(name, body);
    }

    let calls_query =
        tree_sitter::Query::new(&language, "(call_expression function: (identifier) @fn)").unwrap();

    let call_capture = calls_query.capture_index_for_name("fn").unwrap();

    let mut aliases = HashSet::new();

    let properties = properties
        .named_children(&mut properties.walk())
        .filter_map(|node| {
            match node.kind() {
                "initializer_list" => {}
                "call_expression" => {
                    let alias = node
                        .child_by_field_name("arguments")
                        .and_then(|n| n.named_child(0))
                        .and_then(|n| n.named_child(0))
                        .and_then(|n| n.utf8_text(source.as_bytes()).ok());

                    if let Some(alias) = alias {
                        aliases.insert(alias);
                    }

                    return None;
                }
                _ => return None,
            }

            let property_name = node
                .named_child(0)
                .and_then(|n| n.named_child(0))?
                .utf8_text(source.as_bytes())
                .expect("utf-8 text");

            if option_names.contains(property_name) {
                return None;
            }

            let fn_name = node
                .named_child(1)?
                .utf8_text(source.as_bytes())
                .expect("utf-8 text");

            let body = function_bodies.get(fn_name).unwrap();

            let mut qc = tree_sitter::QueryCursor::new();

            let mut calls_iter = qc
                .captures(&calls_query, body.to_owned(), source.as_bytes())
                .filter_map(|(m, i)| {
                    let c = m.captures()[*i];

                    let node = (c.index == call_capture).then_some(c.node)?;

                    match node.utf8_text(source.as_bytes()).unwrap() {
                        "m_property_bool_ro" => Some("bool"),
                        "m_property_double_ro" => Some("f64"),
                        "m_property_float_ro" => Some("f32"),
                        "m_property_int64_ro" => Some("i64"),
                        "m_property_int_ro" => Some("i64"),
                        "m_property_strdup_ro" => Some("CString"),
                        "property_time" => Some("f64"),
                        _ => None,
                    }
                });

            let mut ts = HashSet::new();

            while let Some(c) = calls_iter.next() {
                ts.insert(*c);
            }

            match ts.len() {
                0 => Some(PropertySpec {
                    name: property_name.to_string(),
                    source: PropertySource::Property,
                    r#type: PropertyType::Unknown(None),
                }),
                1 => Some(PropertySpec {
                    name: property_name.to_string(),
                    source: PropertySource::Property,
                    r#type: PropertyType::Type(ts.into_iter().next().unwrap()),
                }),
                _ => {
                    eprintln!("{property_name}: {ts:?}");
                    None
                }
            }
        })
        .collect::<Vec<_>>();

    // let known_properties = options
    //     .iter()
    //     .map(|o| o.name.as_str())
    //     .chain(properties.iter().map(|o| o.name.as_str()))
    //     .chain(aliases)
    //     .chain(duplicates.iter().map(|n| n.as_str()))
    //     .collect::<HashSet<_>>();

    // These are all aliases
    // let unlisted_properties = HashSet::from_iter(property_list.iter().map(|p| p.as_str()))
    //     .difference(&known_properties)
    //     .map(|n| PropertySpec {
    //         name: n.to_string(),
    //         source: PropertySource::Property,
    //         r#type: PropertyType::Unknown(None),
    //     })
    //     .collect::<Vec<_>>();

    for p in [options, properties].concat() {
        let is_gettable = !matches!(p.name.as_str(), "include" | "profile");
        let is_settable = !matches!(p.name.as_str(), "player-operation-mode");

        let mut impls = Vec::new();

        if is_gettable {
            impls.push("GetProperty");
        }
        if p.source == PropertySource::Option && is_settable {
            impls.push("SetProperty");
        }

        match p.r#type {
            PropertyType::Unknown(Some(info)) => {
                println!("// FIXME");
                println!("// type: {}", info.r#type);
                println!("// default_value: {:?}", info.default_value);
                println!("// choices: {:?}", info.choices);
                println!("// min: {:?}, max: {:?}", info.min, info.max);
                println!(
                    "// plain_property!({}: () = c\"{}\"; impl {});",
                    camelize(&p.name),
                    p.name,
                    impls.join(" + ")
                );
            }
            PropertyType::Unknown(None) => {
                println!("// FIXME");
                println!(
                    "// plain_property!({}: () = c\"{}\"; impl {});",
                    camelize(&p.name),
                    p.name,
                    impls.join(" + ")
                );
            }
            PropertyType::Type(t) => {
                println!(
                    "plain_property!({}: {t} = c\"{}\"; impl {});",
                    camelize(&p.name),
                    p.name,
                    impls.join(" + ")
                );
            }
            PropertyType::Enum {
                choices,
                value_choice,
            } => {
                println!("#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]");
                println!("pub enum {} {{", camelize(&p.name));
                for c in &choices {
                    let n = camelize(&c.name);

                    println!("    #[serde(rename = \"{}\")]", c.name);
                    println!("    {},", c.forced_rust_name.as_ref().unwrap_or(&n))
                }
                if let Some(c) = value_choice {
                    println!("    #[serde(untagged)]");
                    println!("    {c}(i64),");
                }
                println!("}}");

                println!(
                    "plain_property!({}: Self = c\"{}\"; impl {});",
                    camelize(&p.name),
                    p.name,
                    impls.join(" + ")
                );
            }
        }

        println!();
    }

    Ok(())
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct OptionInfo {
    name: String,
    r#type: String,
    default_value: Option<Node<'static>>,
    min: Option<f64>,
    max: Option<f64>,
    choices: Option<Vec<String>>,
}

#[derive(Debug, Clone)]
struct PropertySpec {
    name: String,
    source: PropertySource,
    r#type: PropertyType,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PropertySource {
    Option,
    Property,
}

#[derive(Debug, Clone, PartialEq)]
enum PropertyType {
    Unknown(Option<OptionInfo>),
    Type(&'static str),
    Enum {
        choices: Vec<EnumChoice>,
        value_choice: Option<&'static str>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct EnumChoice {
    /// Uncamelized name
    name: String,
    forced_rust_name: Option<String>,
}

fn camelize(s: &str) -> String {
    if s.is_empty() {
        return "None".to_string();
    }

    let mut camel = String::new();

    let mut next_is_uppercase = true;
    let mut prev_was_number = false;

    for char in s.chars() {
        match char {
            '-' | '_' => next_is_uppercase = true,
            '+' => {
                next_is_uppercase = true;
                camel.push_str("Plus")
            }
            '.' => {
                next_is_uppercase = true;
                if prev_was_number {
                    camel.push('_');
                }
            }
            '0'..='9' => {
                next_is_uppercase = true;
                camel.push(char);
            }
            _ if next_is_uppercase => {
                next_is_uppercase = false;
                camel.push(char.to_ascii_uppercase());
            }
            _ => {
                camel.push(char);
            }
        }

        prev_was_number = char.is_ascii_digit();
    }

    camel
}
