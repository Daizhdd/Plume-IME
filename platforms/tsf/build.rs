fn main(){
    let icons=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/icons");
    println!("cargo:rerun-if-changed={}",icons.display());
    let out=std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let src=out.join("tip.rc");
    let res=out.join("tip.res");
    std::fs::write(&src,"101 ICON \"suyan.ico\"\n102 ICON \"zh.ico\"\n103 ICON \"en.ico\"\n104 ICON \"zh-dark.ico\"\n105 ICON \"en-dark.ico\"\n").unwrap();
    let rc=std::env::var_os("SUYAN_RC").unwrap_or_else(||"rc.exe".into());
    let ok=std::process::Command::new(rc).current_dir(icons).arg("/nologo").arg("/fo").arg(&res).arg(&src).status().expect("Run scripts/env.ps1 or use a Visual Studio developer shell");
    assert!(ok.success());
    println!("cargo:rustc-cdylib-link-arg={}",res.display());
}
