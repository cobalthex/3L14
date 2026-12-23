use build_3l14::ProjectInfo;
use std::ffi::OsStr;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::{fs, io};

fn main()
{
    eprintln!(">>> Running build scripts <<<");

    let ProjectInfo { root_dir, target_dir: out_dir } = ProjectInfo::default();

    let mut assets_symlink_target = out_dir.clone();
    assets_symlink_target.push("assets");

    let mut assets_symlink_src = root_dir.clone();
    assets_symlink_src.push("assets/built");
    match assets_symlink_src.canonicalize()
    {
        Ok(src_path) =>
        {
            // TODO: copy in release builds
            match std::fs::symlink_metadata(&assets_symlink_target)
            {
                // don't panic?
                Ok(meta) if meta.is_symlink() => {},
                Ok(_) => panic!("! out-dir asset dir existed but was not a symlink"),

                Err(err) if err.kind() != ErrorKind::NotFound => panic!("! out-dir asset file '{assets_symlink_target:?}' was unreadable: {err:?}"),

                _ => symlink::symlink_dir(src_path, assets_symlink_target).expect("! Failed to symlink asset directory"),
            }
        }
        Err(err) =>
        {
            println!("cargo::warning=Failed to find assets build dir: {err}\nMaking new one");
            // todo: this can fail with already created error (curiously when dir doesn't exist)
            fs::create_dir_all(assets_symlink_target).expect("Failed to create empty assets target dir");
        },
    }



    // if let Some(bin_name) = env::var_os("CARGO_BIN_NAME")
    // {
    //     if bin_name == "assets_builder"
    //     {
    // symlink?
    let mut thirdparty_dir = root_dir.clone();
    thirdparty_dir.push("3rdparty");

    let mut dxc_dir = thirdparty_dir.join("dxc");
    dxc_dir.push(ProjectInfo::MSVC_TARGET_ARCH_NAME);
    if let Err(e) = copy_dir_all(dxc_dir, &out_dir, Some(&[OsStr::new("dll")]))
    {
        println!("cargo::warning=Failed to copy DXC: {e}");
    }

    let mut sdl_dir = thirdparty_dir.join("sdl");
    sdl_dir.push(ProjectInfo::MSVC_TARGET_ARCH_NAME);
    // individual exes must link against SDL
    if let Err(e) = copy_dir_all(sdl_dir, &out_dir, Some(&[OsStr::new("dll")]))
    {
        println!("cargo::warning=Failed to copy SDL: {e}");
    }
}

fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>, file_exts: Option<&[&OsStr]>) -> io::Result<usize>
{
    let mut copied_count = 0usize;

    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)?
    {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir()
        {
            copied_count += copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()), file_exts)?;
        }
        else
        {
            if let Some(exts) = file_exts
            {
                // hacky slop
                if !exts.contains(&entry.path().extension().unwrap_or(OsStr::new(""))) { continue; }
            }

            fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
            copied_count += 1;
        }
    }

    Ok(copied_count)
}
