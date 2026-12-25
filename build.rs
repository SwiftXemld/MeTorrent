use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/icon.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let assets_dir = manifest_dir.join("assets");
    let rc_file = assets_dir.join("app.rc");
    let res_obj = out_dir.join("mqtorrent_res.o");

    if !rc_file.exists() {
        return;
    }

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "gnu" {
        let status = Command::new("windres")
            .arg("-I")
            .arg(&assets_dir)
            .arg("-i")
            .arg(&rc_file)
            .arg("-O")
            .arg("coff")
            .arg("-o")
            .arg(&res_obj)
            .status()
            .expect("failed to run windres (ensure MinGW bin is in PATH)");
        assert!(status.success(), "windres failed with status {status}");
        println!(
            "cargo:rustc-link-arg-bin=MqTorrent={}",
            res_obj.display()
        );
    } else if target_env == "msvc" {
        let res_file = out_dir.join("mqtorrent_res.res");
        match Command::new("rc.exe")
            .arg("/nologo")
            .arg("/I")
            .arg(&assets_dir)
            .arg("/fo")
            .arg(&res_file)
            .arg(&rc_file)
            .status()
        {
            Ok(status) if status.success() => {
                println!(
                    "cargo:rustc-link-arg-bin=MqTorrent={}",
                    res_file.display()
                );
            }
            Ok(status) => {
                println!("cargo:warning=rc.exe exited with status {status}; exe icon/version omitted");
            }
            Err(_) => {
                println!("cargo:warning=rc.exe not found in PATH; exe icon/version omitted for MSVC build");
            }
        }
    }
}
