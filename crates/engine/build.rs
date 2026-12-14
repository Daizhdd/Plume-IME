fn main(){
    let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cache/rime/dist");
    println!("cargo:rerun-if-changed=src/adapter.c");
    println!("cargo:rerun-if-changed={}/include/rime_api.h",path.display());
    cc::Build::new().file("src/adapter.c").include(path.join("include")).define("SUYAN_VERSION",concat!("\"",env!("CARGO_PKG_VERSION"),"\"")).compile("suyan_rime");
    println!("cargo:rustc-link-search=native={}/lib",path.display());
    println!("cargo:rustc-link-lib=dylib=rime");
}
