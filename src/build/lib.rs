use std::io::Write;
use std::{env, fs};
use std::path::PathBuf;

pub mod winres;

pub struct ProjectDirs
{
    pub root_dir: PathBuf,
    pub out_dir: PathBuf,
}
impl Default for ProjectDirs
{
    fn default() -> Self
    {
        let root_dir: PathBuf = env::var("CARGO_MANIFEST_DIR").expect("! Failed to get project root").into();

        let out_dir =
        {
            // construct with Env:CARGO_MANIFEST_DIR \target\ Env:PROFILE ?
            let mut out_dir: PathBuf = env::var("OUT_DIR").expect("! Failed to get build target dir").into();
            out_dir.push("../../.."); // gross
            out_dir.canonicalize().expect("! Failed to canonicalize Env:OUT_DIR")
        };

        Self
        {
            root_dir,
            out_dir,
        }
    }
}

pub fn codegen_features()
{
    let cargo_manifest_path = env::var_os("CARGO_MANIFEST_PATH").unwrap();
    let cargo_manifest: toml::Value = toml::from_str(&fs::read_to_string(&cargo_manifest_path).expect("Failed to read cargo manifest")).expect("Failed to parse cargo manifest");

    println!("cargo:rerun-if-changed={}", cargo_manifest_path.display());

    let features = cargo_manifest.get("features")
        .and_then(toml::Value::as_table)
        .map(|table| table.keys().filter(|k| *k != "default").collect::<Box<_>>())
        .unwrap_or_default();

    let mut generated_file = PathBuf::from(env::var_os("OUT_DIR").unwrap()).clone();
    generated_file.push("generated.rs");

    let mut writer = std::fs::File::create(generated_file).unwrap();
    writeln!(writer, "// All of the build features for this crate and if they are enabled").unwrap();
    writeln!(writer, "const BUILD_FEATURES: [(&'static str, bool); {}] = [", features.len()).unwrap();
    for feature in features.iter()
    {
        writeln!(writer, "\t(\"{feature}\", cfg!(feature = \"{feature}\")),").unwrap();
    }
    writeln!(writer, "];").unwrap();
}

pub fn build_exe()
{
    codegen_features();

    winres::generate_windows_resources();
}