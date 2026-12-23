fn main() {
    cc::Build::new().file("src/add.c").compile("add");
    println!("cargo:rerun-if-changed=src/add.c");
}
