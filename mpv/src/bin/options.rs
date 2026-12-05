use mpv::node::Node;
use serde::Deserialize;
use std::{borrow::Cow, ffi::CString};

fn main() {
    println!("use std::ffi::{{CStr, CString}};");
    println!();
    println!("use serde::{{Deserialize, Serialize}};");
    println!();
    println!("use crate::property::{{Color, DefaultOr, GetProperty, PlainProperty, SetProperty}};");
    println!();

    let mpv = mpv::handle::Builder::new().unwrap().build().unwrap();

    let properties: Vec<String> = mpv.get_property(c"property-list").unwrap();

    for name in mpv.get_property::<Vec<String>>(c"options").unwrap() {
        // Skip commandline-only options
        if !properties.contains(&name) || OPTION_BLOCKLIST.contains(&name.as_str()) {
            continue;
        }

        let info: OptionInfo =
            match mpv.get_property(&CString::new(format!("option-info/{name}")).unwrap()) {
                Ok(info) => info,
                Err(mpv::handle::Error::PropertyNotFound) => continue,
                e => panic!("unexpected error: {e:?}"),
            };

        // Skip aliases
        if name != info.name {
            continue;
        }

        let camelized_name = camelize(&name);

        let is_enum = match (info.r#type.as_str(), &info.choices) {
            ("Choice", Some(choices)) => {
                println!("#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]");
                println!("pub enum {camelized_name} {{");
                for choice in choices {
                    if CHOICE_ALIASES.contains(&(&name, choice)) {
                        continue;
                    }

                    println!("    #[serde(rename = \"{choice}\")]");
                    if let Some(new_name) =
                        CHOICE_RENAMES
                            .iter()
                            .find_map(|(option, choice_name, rename)| {
                                (option == &name && choice_name == choice).then_some(rename)
                            })
                    {
                        println!("    {new_name},");
                    } else {
                        println!("    {},", camelize(choice));
                    }
                }

                if info.min.is_some() || info.max.is_some() {
                    println!("    #[serde(untagged)]");
                    let value_case = CHOICE_VALUE_CASE_NAMES
                        .iter()
                        .find_map(|(option, value_case)| (option == &name).then_some(*value_case))
                        .unwrap_or("Value");
                    println!("    {value_case}(i64),");
                }

                println!("}}");

                true
            }
            _ => {
                println!("pub struct {camelized_name};");
                false
            }
        };

        println!();
        println!("impl PlainProperty for {camelized_name} {{");
        match (info.r#type.as_str(), &info.default_value, &info.choices) {
            ("Flag", None | Some(Node::Flag(_)), None) => println!("    type Value = bool;"),

            ("Double" | "Aspect", None | Some(Node::Double(_)), None) => {
                println!("    type Value = f64;")
            }

            ("Double", default, None)
                if default == &Some(Node::String(Cow::Borrowed(c"default"))) =>
            {
                println!("    type Value = DefaultOr<f64>;")
            }

            ("Float", None | Some(Node::Double(_)), None) => println!("    type Value = f32;"),

            ("Float", default, None)
                if default == &Some(Node::String(Cow::Borrowed(c"default"))) =>
            {
                println!("    type Value = DefaultOr<f32>;")
            }

            ("Integer" | "Integer64", None | Some(Node::Int64(_)), None) => {
                println!("    type Value = i64;")
            }

            ("ByteSize", None | Some(Node::Int64(_)), None) => println!("    type Value = i64;"),

            ("String", None | Some(Node::String(_)), None) => println!("    type Value = CString;"),

            ("Color", None | Some(Node::String(_)), None) => println!("    type Value = Color;"),

            ("String list", None | Some(Node::Array(_)), None) => {
                println!("    type Value = Vec<CString>;")
            }

            _ if is_enum => println!("    type Value = Self;"),

            _ => {
                println!("    // type: {}", info.r#type);
                println!("    // default_value: {:?}", info.default_value);
                println!("    // choices: {:?}", info.choices);
                println!("    type Value = ();");
            }
        }
        println!();
        println!("    const NAME: &CStr = c\"{}\";", name);
        println!("}}");
        println!();

        if !SET_ONLY_OPTIONS.contains(&name.as_str()) {
            println!("impl GetProperty for {camelized_name} {{}}");
            println!();
        }

        if !READ_ONLY_OPTIONS.contains(&name.as_str()) {
            println!("impl SetProperty for {camelized_name} {{}}");
            println!();
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct OptionInfo {
    name: String,
    r#type: String,
    // set_from_commandline: bool,
    // set_locally: bool,
    // expects_file: bool,
    default_value: Option<Node<'static>>,
    min: Option<f64>,
    max: Option<f64>,
    choices: Option<Vec<String>>,
}

const CHOICE_ALIASES: &[(&str, &str); 10] = &[
    ("play-direction", "+"),
    ("play-direction", "-"),
    ("play-dir", "+"),
    ("play-dir", "-"),
    ("playlist-start", "no"),
    ("loop-playlist", "yes"),
    ("loop-file", "yes"),
    ("hr-seek", "always"),
    ("screenshot-format", "jpeg"),
    ("vo-image-format", "jpeg"),
];

const CHOICE_RENAMES: &[(&str, &str, &str); 11] = &[
    ("osd-level", "0", "Level0"),
    ("osd-level", "1", "Level1"),
    ("osd-level", "2", "Level2"),
    ("osd-level", "3", "Level3"),
    ("curl-http-version", "1.0", "V1_0"),
    ("curl-http-version", "1.1", "V1_1"),
    ("curl-http-version", "2", "V2"),
    ("curl-http-version", "2tls", "V2Tls"),
    ("curl-http-version", "2-prior-knowledge", "V2PriorKnowledge"),
    ("curl-http-version", "3", "V3"),
    ("curl-http-version", "3only", "V3Only"),
];

const CHOICE_VALUE_CASE_NAMES: &[(&str, &str); 35] = &[
    ("hwdec-software-fallback", "AfterFrames"),
    ("video-backward-overlap", "Keyframes"),
    ("audio-backward-overlap", "Keyframes"),
    ("frames", "Frames"),
    ("hwdec-extra-frames", "Frames"),
    ("pipewire-buffer", "Ms"),
    ("pulse-buffer", "Ms"),
    ("cursor-autohide", "AfterMs"),
    ("ontop-level", "Level"),
    ("screen", "Index"),
    ("fs-screen", "Index"),
    ("drm-draw-plane", "Index"),
    ("drm-drmprime-video-plane", "Index"),
    ("edition", "Index"),
    ("playlist-start", "Index"),
    ("target-peak", "Nits"),
    ("hdr-reference-white", "Nits"),
    ("sub-hdr-peak", "Nits"),
    ("image-subs-hdr-peak", "Nits"),
    ("dither-depth", "Bits"),
    ("target-contrast", "Ratio"),
    ("icc-force-contrast", "Ratio"),
    ("cuda-decode-device", "Device"),
    ("zimg-threads", "Threads"),
    ("ab-loop-count", "Times"),
    ("loop-playlist", "Times"),
    ("loop-file", "Times"),
    ("aid", "Id"),
    ("vid", "Id"),
    ("sid", "Id"),
    ("secondary-sid", "Id"),
    ("hls-bitrate", "Bitrate"),
    ("autosync", "Factor"),
    ("dvd-region", "Code"),
    ("video-rotate", "Degrees"),
];

const OPTION_BLOCKLIST: &[&str; 1] = &["playlist"];

const SET_ONLY_OPTIONS: &[&str; 2] = &["include", "profile"];

const READ_ONLY_OPTIONS: &[&str; 1] = &["player-operation-mode"];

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
