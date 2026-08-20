# AuraNet Core - Rust Build Script

use std::env;
use std::path::PathBuf;

fn main() {
    // Tell cargo to re-run if proto files change
    println!("cargo:rerun-if-changed=proto/auranet.proto");
    
    // Tell cargo to re-run if UDL file changes
    println!("cargo:rerun-if-changed=src/auranet.udl");
    
    // Generate protobuf Rust code
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    
    prost_build::Config::new()
        .out_dir(&out_dir)
        .compile_protos(&["proto/auranet.proto"], &["proto/"])
        .expect("Failed to compile protobuf files");
    
    // Generate UniFFI bindings
    uniffi::generate_scaffolding("./src/auranet.udl")
        .expect("Failed to generate UniFFI scaffolding");
}
